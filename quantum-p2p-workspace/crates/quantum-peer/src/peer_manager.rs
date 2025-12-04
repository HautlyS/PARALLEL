//! Quantum-inspired peer management and selection

use crate::{Complex, StateVector};
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::hash::Hash;
use std::time::{Duration, Instant};

/// Observed metrics for a peer
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PeerMetrics {
    /// Recent latency samples (ms)
    #[serde(skip)]
    latency_samples: Vec<f64>,
    /// Successful interactions
    pub success_count: u64,
    /// Failed interactions
    pub failure_count: u64,
    /// Total bytes transferred
    pub bytes_transferred: u64,
    /// Last interaction timestamp
    #[serde(skip)]
    last_interaction: Option<Instant>,
    /// Total connection uptime
    #[serde(with = "duration_serde")]
    pub connection_uptime: Duration,
}

mod duration_serde {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use std::time::Duration;

    pub fn serialize<S>(duration: &Duration, serializer: S) -> Result<S::Ok, S::Error>
    where S: Serializer {
        duration.as_secs_f64().serialize(serializer)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Duration, D::Error>
    where D: Deserializer<'de> {
        let secs = f64::deserialize(deserializer)?;
        Ok(Duration::from_secs_f64(secs))
    }
}

impl Default for PeerMetrics {
    fn default() -> Self {
        Self {
            latency_samples: Vec::with_capacity(100),
            success_count: 0,
            failure_count: 0,
            bytes_transferred: 0,
            last_interaction: None,
            connection_uptime: Duration::ZERO,
        }
    }
}

impl PeerMetrics {
    /// Average latency in ms
    pub fn avg_latency(&self) -> f64 {
        if self.latency_samples.is_empty() {
            return 500.0; // Default high latency
        }
        self.latency_samples.iter().sum::<f64>() / self.latency_samples.len() as f64
    }

    /// P95 latency
    pub fn p95_latency(&self) -> f64 {
        if self.latency_samples.is_empty() {
            return 1000.0;
        }
        let mut sorted = self.latency_samples.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let idx = (sorted.len() as f64 * 0.95) as usize;
        sorted.get(idx.min(sorted.len() - 1)).copied().unwrap_or(1000.0)
    }

    /// Reliability score [0, 1]
    pub fn reliability(&self) -> f64 {
        let total = self.success_count + self.failure_count;
        if total == 0 {
            return 0.5; // Neutral prior
        }
        self.success_count as f64 / total as f64
    }

    /// Throughput in bytes/sec
    pub fn throughput(&self) -> f64 {
        let secs = self.connection_uptime.as_secs_f64().max(1.0);
        self.bytes_transferred as f64 / secs
    }

    /// Freshness score [0, 1] - decays over time
    pub fn freshness(&self) -> f64 {
        match self.last_interaction {
            Some(instant) => {
                let age = instant.elapsed().as_secs_f64();
                (-age / 300.0).exp() // Decays over 5 minutes
            }
            None => 0.1,
        }
    }

    /// Composite quality score [0, 1]
    pub fn composite_score(&self) -> f64 {
        let latency_score = 1.0 / (1.0 + self.avg_latency() / 100.0);
        let reliability_score = self.reliability();
        let throughput_score = (self.throughput() / 1_000_000.0).min(1.0);
        let freshness_score = self.freshness();

        // Weighted combination
        0.30 * latency_score
            + 0.40 * reliability_score
            + 0.20 * throughput_score
            + 0.10 * freshness_score
    }

    /// Record a new observation
    pub fn observe(&mut self, success: bool, latency_ms: f64, bytes: u64) {
        // Update latency samples (keep last 100)
        self.latency_samples.push(latency_ms);
        if self.latency_samples.len() > 100 {
            self.latency_samples.remove(0);
        }

        if success {
            self.success_count += 1;
        } else {
            self.failure_count += 1;
        }

        self.bytes_transferred += bytes;
        self.last_interaction = Some(Instant::now());
    }
}

/// Quantum state for a peer
#[derive(Clone, Debug)]
pub struct PeerState {
    /// Complex amplitude for quantum selection
    pub amplitude: Complex,
    /// Observed metrics
    pub metrics: PeerMetrics,
    /// Local temperature for annealing
    pub temperature: f64,
}

impl Default for PeerState {
    fn default() -> Self {
        Self {
            amplitude: Complex::ONE,
            metrics: PeerMetrics::default(),
            temperature: 1.0,
        }
    }
}

impl PeerState {
    /// Selection probability |α|²
    #[inline]
    pub fn probability(&self) -> f64 {
        self.amplitude.magnitude_squared()
    }

    /// Update amplitude based on observation
    pub fn observe(&mut self, success: bool, latency_ms: f64, bytes: u64) {
        self.metrics.observe(success, latency_ms, bytes);

        // Phase rotation based on outcome
        let phase_shift = if success {
            0.1 * (100.0 / latency_ms.max(1.0)).min(1.0)
        } else {
            -0.2
        };
        self.amplitude = self.amplitude * Complex::exp_i(phase_shift);

        // Scale magnitude based on score
        let score = self.metrics.composite_score();
        let scale = 0.9 + 0.2 * score;
        self.amplitude = self.amplitude * scale;
    }
}

/// Quantum-inspired peer manager
pub struct QuantumPeerManager<PI: Clone + Eq + Hash> {
    states: HashMap<PI, PeerState>,
    global_temperature: f64,
    iteration: u64,
    /// Grover amplification threshold
    pub grover_threshold: f64,
    /// Annealing cooling rate
    pub cooling_rate: f64,
}

impl<PI: Clone + Eq + Hash> Default for QuantumPeerManager<PI> {
    fn default() -> Self {
        Self::new()
    }
}

impl<PI: Clone + Eq + Hash> QuantumPeerManager<PI> {
    pub fn new() -> Self {
        Self {
            states: HashMap::new(),
            global_temperature: 1.0,
            iteration: 0,
            grover_threshold: 0.6,
            cooling_rate: 0.01,
        }
    }

    /// Number of managed peers
    pub fn len(&self) -> usize {
        self.states.len()
    }

    pub fn is_empty(&self) -> bool {
        self.states.is_empty()
    }

    /// Add a new peer
    pub fn add_peer(&mut self, peer: PI) {
        if self.states.contains_key(&peer) {
            return;
        }
        let n = (self.states.len() + 1) as f64;
        let mut state = PeerState::default();
        state.amplitude = Complex::new(1.0 / n.sqrt(), 0.0);
        self.states.insert(peer, state);
        self.normalize();
    }

    /// Remove a peer
    pub fn remove_peer(&mut self, peer: &PI) -> Option<PeerState> {
        let state = self.states.remove(peer);
        if state.is_some() {
            self.normalize();
        }
        state
    }

    /// Check if peer exists
    pub fn contains(&self, peer: &PI) -> bool {
        self.states.contains_key(peer)
    }

    /// Get peer state
    pub fn get(&self, peer: &PI) -> Option<&PeerState> {
        self.states.get(peer)
    }

    /// Get all peers
    pub fn peers(&self) -> impl Iterator<Item = &PI> {
        self.states.keys()
    }

    /// Record observation for a peer
    pub fn observe(&mut self, peer: &PI, success: bool, latency_ms: f64, bytes: u64) {
        if let Some(state) = self.states.get_mut(peer) {
            state.observe(success, latency_ms, bytes);
        }
    }

    /// Normalize all amplitudes (Σ|αᵢ|² = 1)
    pub fn normalize(&mut self) {
        let total: f64 = self.states.values().map(|s| s.probability()).sum();
        if total > 0.0 {
            let factor = 1.0 / total.sqrt();
            for state in self.states.values_mut() {
                state.amplitude = state.amplitude * factor;
            }
        }
    }

    /// Apply quantum interference between similar peers
    pub fn apply_interference(&mut self) {
        let peers: Vec<PI> = self.states.keys().cloned().collect();
        let n = peers.len();
        if n < 2 {
            return;
        }

        // Calculate interference contributions
        let mut updates: Vec<(PI, Complex)> = Vec::with_capacity(n);

        for peer_i in &peers {
            let state_i = self.states.get(peer_i).unwrap();
            let score_i = state_i.metrics.composite_score();
            let mut interference = Complex::ZERO;

            for peer_j in &peers {
                if peer_i == peer_j {
                    continue;
                }

                let state_j = self.states.get(peer_j).unwrap();
                let score_j = state_j.metrics.composite_score();

                // Similarity measure
                let similarity = 1.0 - (score_i - score_j).abs();

                // Constructive interference for similar high-quality peers
                if similarity > 0.7 && score_j > 0.5 {
                    let contribution = state_j.amplitude * (similarity * 0.05);
                    interference = interference + contribution;
                }
            }

            updates.push((peer_i.clone(), interference));
        }

        // Apply interference
        for (peer, interference) in updates {
            if let Some(state) = self.states.get_mut(&peer) {
                state.amplitude = state.amplitude + interference;
            }
        }

        self.normalize();
    }

    /// Grover amplification: boost high-quality peers
    pub fn grover_amplify(&mut self) {
        // Identify "good" peers (oracle)
        let good_peers: Vec<PI> = self
            .states
            .iter()
            .filter(|(_, s)| s.metrics.composite_score() > self.grover_threshold)
            .map(|(p, _)| p.clone())
            .collect();

        if good_peers.is_empty() {
            return;
        }

        // Oracle: flip phase of good peers
        for peer in &good_peers {
            if let Some(state) = self.states.get_mut(peer) {
                state.amplitude = -state.amplitude;
            }
        }

        // Diffusion: inversion about mean
        let n = self.states.len() as f64;
        let mean = self
            .states
            .values()
            .fold(Complex::ZERO, |acc, s| acc + s.amplitude)
            * (1.0 / n);

        for state in self.states.values_mut() {
            state.amplitude = mean * 2.0 - state.amplitude;
        }

        // Undo oracle (to keep correct phase)
        for peer in &good_peers {
            if let Some(state) = self.states.get_mut(peer) {
                state.amplitude = -state.amplitude;
            }
        }

        self.normalize();
    }

    /// Simulated quantum annealing
    pub fn quantum_anneal(&mut self, rng: &mut impl Rng) {
        self.iteration += 1;

        // Cool down
        self.global_temperature = 1.0 / (1.0 + self.cooling_rate * self.iteration as f64);

        for state in self.states.values_mut() {
            // Tunneling probability
            let tunnel_prob = (-1.0 / self.global_temperature.max(0.01)).exp();

            if rng.gen::<f64>() < tunnel_prob * 0.1 {
                // Random perturbation (quantum tunneling)
                let perturbation = Complex::new(
                    rng.gen_range(-0.1..0.1),
                    rng.gen_range(-0.1..0.1),
                );
                state.amplitude = state.amplitude + perturbation;
            }
        }

        self.normalize();
    }

    /// Select a peer using quantum probability
    pub fn select(&self, rng: &mut impl Rng) -> Option<PI> {
        if self.states.is_empty() {
            return None;
        }

        let total_prob: f64 = self.states.values().map(|s| s.probability()).sum();
        if total_prob == 0.0 {
            return self.states.keys().next().cloned();
        }

        let mut threshold = rng.gen::<f64>() * total_prob;

        for (peer, state) in &self.states {
            threshold -= state.probability();
            if threshold <= 0.0 {
                return Some(peer.clone());
            }
        }

        self.states.keys().next().cloned()
    }

    /// Select top-k peers by probability
    pub fn select_top_k(&self, k: usize) -> Vec<PI> {
        let mut peers: Vec<_> = self
            .states
            .iter()
            .map(|(p, s)| (p.clone(), s.probability()))
            .collect();

        peers.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        peers.truncate(k);
        peers.into_iter().map(|(p, _)| p).collect()
    }

    /// Run full optimization cycle
    pub fn optimize_cycle(&mut self, rng: &mut impl Rng) {
        self.apply_interference();
        self.grover_amplify();
        self.quantum_anneal(rng);
    }

    /// Convert to state vector for advanced operations
    pub fn to_state_vector(&self) -> (Vec<PI>, StateVector) {
        let peers: Vec<PI> = self.states.keys().cloned().collect();
        let mut sv = StateVector::new(peers.len());

        for (i, peer) in peers.iter().enumerate() {
            if let Some(state) = self.states.get(peer) {
                sv[i] = state.amplitude;
            }
        }

        (peers, sv)
    }

    /// Get statistics
    pub fn stats(&self) -> ManagerStats {
        let probs: Vec<f64> = self.states.values().map(|s| s.probability()).collect();
        let scores: Vec<f64> = self
            .states
            .values()
            .map(|s| s.metrics.composite_score())
            .collect();

        ManagerStats {
            num_peers: self.states.len(),
            avg_probability: probs.iter().sum::<f64>() / probs.len().max(1) as f64,
            max_probability: probs.iter().cloned().fold(0.0, f64::max),
            min_probability: probs.iter().cloned().fold(1.0, f64::min),
            avg_score: scores.iter().sum::<f64>() / scores.len().max(1) as f64,
            temperature: self.global_temperature,
            iteration: self.iteration,
        }
    }
}

/// Manager statistics
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ManagerStats {
    pub num_peers: usize,
    pub avg_probability: f64,
    pub max_probability: f64,
    pub min_probability: f64,
    pub avg_score: f64,
    pub temperature: f64,
    pub iteration: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_peer_manager_basic() {
        let mut manager: QuantumPeerManager<u32> = QuantumPeerManager::new();
        let mut rng = rand::thread_rng();

        // Add peers
        for i in 0..5 {
            manager.add_peer(i);
        }

        assert_eq!(manager.len(), 5);

        // Simulate interactions
        for _ in 0..50 {
            manager.observe(&0, true, 50.0, 1000);
            manager.observe(&1, true, 100.0, 500);
            manager.observe(&2, false, 500.0, 0);
            manager.observe(&3, true, 75.0, 800);
            manager.observe(&4, true, 200.0, 300);
        }

        // Optimize
        for _ in 0..10 {
            manager.optimize_cycle(&mut rng);
        }

        // Peer 0 should have highest probability (best metrics)
        let top = manager.select_top_k(1);
        assert_eq!(top[0], 0);
    }

    #[test]
    fn test_grover_amplification() {
        let mut manager: QuantumPeerManager<u32> = QuantumPeerManager::new();

        for i in 0..8 {
            manager.add_peer(i);
        }

        // Make peer 3 the "good" one
        for _ in 0..100 {
            manager.observe(&3, true, 30.0, 5000);
        }

        let prob_before = manager.get(&3).unwrap().probability();
        manager.grover_amplify();
        let prob_after = manager.get(&3).unwrap().probability();

        assert!(prob_after > prob_before);
    }
}
