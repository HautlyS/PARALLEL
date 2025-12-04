//! Quantum walk-based network discovery

use crate::Complex;
use rand::Rng;
use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::Hash;

/// Quantum walk state for network exploration
#[derive(Clone, Debug)]
pub struct NodeState {
    pub amplitude: Complex,
    pub coin_state: Vec<f64>,
}

impl Default for NodeState {
    fn default() -> Self {
        Self {
            amplitude: Complex::ZERO,
            coin_state: Vec::new(),
        }
    }
}

/// Quantum walk-based network discovery
pub struct QuantumWalkDiscovery<N: Clone + Eq + Hash> {
    /// Network adjacency
    adjacency: HashMap<N, Vec<N>>,
    /// Amplitude at each node
    amplitudes: HashMap<N, Complex>,
    /// Visited nodes
    visited: HashSet<N>,
    /// Walk history
    history: VecDeque<N>,
    /// Maximum history size
    max_history: usize,
}

impl<N: Clone + Eq + Hash> Default for QuantumWalkDiscovery<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<N: Clone + Eq + Hash> QuantumWalkDiscovery<N> {
    pub fn new() -> Self {
        Self {
            adjacency: HashMap::new(),
            amplitudes: HashMap::new(),
            visited: HashSet::new(),
            history: VecDeque::new(),
            max_history: 1000,
        }
    }

    /// Initialize walk from a starting node
    pub fn init(&mut self, start: N) {
        self.amplitudes.clear();
        self.amplitudes.insert(start.clone(), Complex::ONE);
        self.visited.clear();
        self.visited.insert(start.clone());
        self.history.clear();
        self.history.push_back(start);
    }

    /// Add edge to the network graph
    pub fn add_edge(&mut self, from: N, to: N) {
        self.adjacency
            .entry(from.clone())
            .or_default()
            .push(to.clone());
        self.adjacency.entry(to).or_default().push(from);
    }

    /// Add node with neighbors
    pub fn add_node(&mut self, node: N, neighbors: Vec<N>) {
        for neighbor in neighbors {
            self.add_edge(node.clone(), neighbor);
        }
    }

    /// Get node degree
    pub fn degree(&self, node: &N) -> usize {
        self.adjacency.get(node).map(|v| v.len()).unwrap_or(0)
    }

    /// Grover coin operator for a node
    fn grover_coin(&self, degree: usize) -> Vec<Vec<f64>> {
        if degree == 0 {
            return vec![vec![1.0]];
        }

        let n = degree as f64;
        let diag = 2.0 / n - 1.0;
        let off_diag = 2.0 / n;

        (0..degree)
            .map(|i| {
                (0..degree)
                    .map(|j| if i == j { diag } else { off_diag })
                    .collect()
            })
            .collect()
    }

    /// Hadamard coin operator
    #[allow(dead_code)]
    fn hadamard_coin(&self, degree: usize) -> Vec<Vec<f64>> {
        if degree == 0 {
            return vec![vec![1.0]];
        }

        let factor = 1.0 / (degree as f64).sqrt();
        vec![vec![factor; degree]; degree]
    }

    /// Single step of quantum walk
    pub fn step(&mut self) {
        let mut new_amplitudes: HashMap<N, Complex> = HashMap::new();

        for (node, amplitude) in &self.amplitudes {
            let neighbors = match self.adjacency.get(node) {
                Some(n) if !n.is_empty() => n,
                _ => continue,
            };

            let degree = neighbors.len();
            let coin = self.grover_coin(degree);

            // Apply coin and shift
            for (i, neighbor) in neighbors.iter().enumerate() {
                // Coin operation distributes amplitude
                let mut contribution = Complex::ZERO;
                for (j, _) in neighbors.iter().enumerate() {
                    contribution = contribution + *amplitude * coin[i][j];
                }

                // Normalize by degree
                contribution = contribution * (1.0 / (degree as f64).sqrt());

                // Add to neighbor's amplitude
                let entry = new_amplitudes.entry(neighbor.clone()).or_insert(Complex::ZERO);
                *entry = *entry + contribution;

                // Mark as visited
                self.visited.insert(neighbor.clone());
            }
        }

        // Normalize
        let total: f64 = new_amplitudes.values().map(|a| a.magnitude_squared()).sum();
        if total > 0.0 {
            let factor = 1.0 / total.sqrt();
            for amp in new_amplitudes.values_mut() {
                *amp = *amp * factor;
            }
        }

        self.amplitudes = new_amplitudes;

        // Update history
        if let Some(top_node) = self.top_node() {
            self.history.push_back(top_node);
            if self.history.len() > self.max_history {
                self.history.pop_front();
            }
        }
    }

    /// Run multiple steps
    pub fn walk(&mut self, steps: usize) {
        for _ in 0..steps {
            self.step();
        }
    }

    /// Get node with highest probability
    pub fn top_node(&self) -> Option<N> {
        self.amplitudes
            .iter()
            .max_by(|a, b| {
                a.1.magnitude_squared()
                    .partial_cmp(&b.1.magnitude_squared())
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|(n, _)| n.clone())
    }

    /// Get top-k nodes by probability
    pub fn top_k(&self, k: usize) -> Vec<(N, f64)> {
        let mut nodes: Vec<_> = self
            .amplitudes
            .iter()
            .map(|(n, a)| (n.clone(), a.magnitude_squared()))
            .collect();

        nodes.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        nodes.truncate(k);
        nodes
    }

    /// Sample a node according to quantum probability
    pub fn sample(&self, rng: &mut impl Rng) -> Option<N> {
        if self.amplitudes.is_empty() {
            return None;
        }

        let total: f64 = self.amplitudes.values().map(|a| a.magnitude_squared()).sum();
        if total == 0.0 {
            return self.amplitudes.keys().next().cloned();
        }

        let mut threshold = rng.gen::<f64>() * total;

        for (node, amp) in &self.amplitudes {
            threshold -= amp.magnitude_squared();
            if threshold <= 0.0 {
                return Some(node.clone());
            }
        }

        self.amplitudes.keys().next().cloned()
    }

    /// Mark nodes satisfying predicate (Grover oracle)
    pub fn mark<F>(&mut self, predicate: F)
    where
        F: Fn(&N) -> bool,
    {
        for (node, amplitude) in &mut self.amplitudes {
            if predicate(node) {
                *amplitude = -*amplitude;
            }
        }
    }

    /// Grover diffusion on current amplitudes
    pub fn diffuse(&mut self) {
        let n = self.amplitudes.len() as f64;
        if n == 0.0 {
            return;
        }

        let mean = self
            .amplitudes
            .values()
            .fold(Complex::ZERO, |acc, &a| acc + a)
            * (1.0 / n);

        for amplitude in self.amplitudes.values_mut() {
            *amplitude = mean * 2.0 - *amplitude;
        }
    }

    /// Grover search iteration (mark + diffuse)
    pub fn grover_iterate<F>(&mut self, predicate: F)
    where
        F: Fn(&N) -> bool,
    {
        self.mark(&predicate);
        self.diffuse();
    }

    /// Discover nodes matching criteria
    pub fn discover<F>(&mut self, steps: usize, iterations: usize, predicate: F) -> Vec<N>
    where
        F: Fn(&N) -> bool + Clone,
    {
        for _ in 0..iterations {
            // Walk to explore
            self.walk(steps);

            // Grover amplification
            self.grover_iterate(predicate.clone());
        }

        // Return top nodes
        self.top_k(10).into_iter().map(|(n, _)| n).collect()
    }

    /// Get all visited nodes
    pub fn visited_nodes(&self) -> impl Iterator<Item = &N> {
        self.visited.iter()
    }

    /// Get number of visited nodes
    pub fn visited_count(&self) -> usize {
        self.visited.len()
    }

    /// Get probability at a node
    pub fn probability(&self, node: &N) -> f64 {
        self.amplitudes
            .get(node)
            .map(|a| a.magnitude_squared())
            .unwrap_or(0.0)
    }

    /// Get walk statistics
    pub fn stats(&self) -> WalkStats {
        let probs: Vec<f64> = self.amplitudes.values().map(|a| a.magnitude_squared()).collect();

        WalkStats {
            nodes_with_amplitude: self.amplitudes.len(),
            total_visited: self.visited.len(),
            max_probability: probs.iter().cloned().fold(0.0, f64::max),
            entropy: -probs
                .iter()
                .filter(|&&p| p > 0.0)
                .map(|&p| p * p.ln())
                .sum::<f64>(),
        }
    }
}

/// Walk statistics
#[derive(Clone, Debug)]
pub struct WalkStats {
    pub nodes_with_amplitude: usize,
    pub total_visited: usize,
    pub max_probability: f64,
    pub entropy: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quantum_walk_basic() {
        let mut walk: QuantumWalkDiscovery<u32> = QuantumWalkDiscovery::new();

        // Create a simple graph: 0 -- 1 -- 2 -- 3
        walk.add_edge(0, 1);
        walk.add_edge(1, 2);
        walk.add_edge(2, 3);

        walk.init(0);
        walk.walk(5);

        // Should have spread to other nodes
        assert!(walk.visited_count() > 1);
        println!("Top nodes: {:?}", walk.top_k(4));
    }

    #[test]
    fn test_grover_search() {
        let mut walk: QuantumWalkDiscovery<u32> = QuantumWalkDiscovery::new();

        // Create a star graph with center 0
        for i in 1..=8 {
            walk.add_edge(0, i);
        }

        walk.init(0);

        // Search for node 5
        let found = walk.discover(3, 5, |&n| n == 5);

        println!("Found nodes: {:?}", found);
        // Node 5 should be among top results
    }

    #[test]
    fn test_walk_on_ring() {
        let mut walk: QuantumWalkDiscovery<u32> = QuantumWalkDiscovery::new();

        // Create a ring: 0 -- 1 -- 2 -- 3 -- 0
        let n = 8;
        for i in 0..n {
            walk.add_edge(i, (i + 1) % n);
        }

        walk.init(0);
        walk.walk(10);

        let stats = walk.stats();
        println!("Walk stats: {:?}", stats);

        // Quantum walk on ring should spread more uniformly
        assert!(stats.nodes_with_amplitude > 1);
    }
}
