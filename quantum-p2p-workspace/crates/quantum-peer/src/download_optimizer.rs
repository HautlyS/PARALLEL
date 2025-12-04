//! QAOA-inspired download optimization

use crate::{Complex, StateVector};
use rand::Rng;
use serde::{Deserialize, Serialize};

/// Provider state for download optimization
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProviderState {
    pub id: usize,
    pub estimated_speed: f64,      // bytes/sec
    pub current_load: f64,         // 0.0 to 1.0
    pub available_chunks: Vec<u64>, // chunk indices
    pub reliability: f64,          // 0.0 to 1.0
}

impl ProviderState {
    pub fn new(id: usize) -> Self {
        Self {
            id,
            estimated_speed: 1_000_000.0, // 1 MB/s default
            current_load: 0.0,
            available_chunks: Vec::new(),
            reliability: 0.8,
        }
    }

    /// Cost function for this provider
    pub fn cost(&self) -> f64 {
        let load_factor = 1.0 + self.current_load * 2.0;
        let speed_factor = 1_000_000.0 / self.estimated_speed.max(1.0);
        let reliability_factor = 1.0 / self.reliability.max(0.1);

        load_factor * speed_factor * reliability_factor
    }
}

/// Download plan result
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DownloadPlan {
    /// Provider ID -> chunk indices to download
    pub assignments: Vec<(usize, Vec<u64>)>,
    /// Estimated total time
    pub estimated_time: f64,
    /// Optimization score
    pub score: f64,
}

/// QAOA-inspired download optimizer
pub struct QAOAOptimizer {
    providers: Vec<ProviderState>,
    /// QAOA gamma parameters (problem layer)
    gamma: Vec<f64>,
    /// QAOA beta parameters (mixer layer)
    beta: Vec<f64>,
    /// Number of QAOA layers
    layers: usize,
    /// State vector for optimization
    state: StateVector,
}

impl QAOAOptimizer {
    pub fn new(num_providers: usize, layers: usize) -> Self {
        let providers: Vec<ProviderState> = (0..num_providers)
            .map(ProviderState::new)
            .collect();

        // Initialize parameters (could be optimized classically)
        let gamma = vec![0.5; layers];
        let beta = vec![0.5; layers];

        // State vector: 2^n states for n providers (each can be selected or not)
        let state_size = 1 << num_providers;
        let state = StateVector::uniform(state_size);

        Self {
            providers,
            gamma,
            beta,
            layers,
            state,
        }
    }

    /// Update provider information
    pub fn update_provider(&mut self, id: usize, speed: f64, load: f64, reliability: f64) {
        if let Some(provider) = self.providers.get_mut(id) {
            provider.estimated_speed = speed;
            provider.current_load = load;
            provider.reliability = reliability;
        }
    }

    /// Set available chunks for a provider
    pub fn set_available_chunks(&mut self, id: usize, chunks: Vec<u64>) {
        if let Some(provider) = self.providers.get_mut(id) {
            provider.available_chunks = chunks;
        }
    }

    /// Problem Hamiltonian: cost of a configuration
    fn problem_cost(&self, config: usize) -> f64 {
        let mut total_cost = 0.0;

        for (i, provider) in self.providers.iter().enumerate() {
            if (config >> i) & 1 == 1 {
                total_cost += provider.cost();
            }
        }

        // Penalty for selecting too few providers
        let selected_count = (config as u32).count_ones() as f64;
        if selected_count == 0.0 {
            total_cost += 100.0;
        }

        total_cost
    }

    /// Apply problem unitary: e^{-i γ H_problem}
    fn apply_problem_layer(&mut self, gamma: f64) {
        let n = self.state.len();
        let phases: Vec<f64> = (0..n)
            .map(|config| -gamma * self.problem_cost(config))
            .collect();

        self.state.apply_phase(&phases);
    }

    /// Apply mixer unitary: e^{-i β H_mixer}
    fn apply_mixer_layer(&mut self, beta: f64) {
        // Simplified mixer: X rotations on each "qubit"
        let n_providers = self.providers.len();
        let n_states = self.state.len();

        let cos_beta = beta.cos();
        let sin_beta = beta.sin();

        let mut new_amplitudes = vec![Complex::ZERO; n_states];

        for config in 0..n_states {
            let amp = self.state[config];

            for qubit in 0..n_providers {
                let flipped = config ^ (1 << qubit);

                // X rotation mixes |0⟩ and |1⟩
                new_amplitudes[config] = new_amplitudes[config] + amp * cos_beta;
                new_amplitudes[flipped] = new_amplitudes[flipped] + amp * Complex::new(0.0, -sin_beta);
            }
        }

        // Normalize
        let norm: f64 = new_amplitudes.iter().map(|a| a.magnitude_squared()).sum();
        if norm > 0.0 {
            let factor = 1.0 / norm.sqrt();
            for amp in &mut new_amplitudes {
                *amp = *amp * factor;
            }
        }

        for (i, amp) in new_amplitudes.into_iter().enumerate() {
            self.state[i] = amp;
        }
    }

    /// Run QAOA circuit
    pub fn run_qaoa(&mut self) {
        // Reset to uniform superposition
        self.state = StateVector::uniform(self.state.len());

        // Apply QAOA layers
        for layer in 0..self.layers {
            self.apply_problem_layer(self.gamma[layer]);
            self.apply_mixer_layer(self.beta[layer]);
        }
    }

    /// Sample best configuration
    pub fn sample_best(&self, rng: &mut impl Rng, samples: usize) -> usize {
        let mut best_config = 0;
        let mut best_cost = f64::MAX;

        for _ in 0..samples {
            let config = self.state.sample(rng);
            let cost = self.problem_cost(config);

            if cost < best_cost {
                best_cost = cost;
                best_config = config;
            }
        }

        best_config
    }

    /// Optimize and create download plan
    pub fn optimize(&mut self, chunks: &[u64], rng: &mut impl Rng) -> DownloadPlan {
        // Run QAOA
        self.run_qaoa();

        // Sample best configuration
        let best_config = self.sample_best(rng, 100);

        // Create assignments
        let selected_providers: Vec<usize> = (0..self.providers.len())
            .filter(|&i| (best_config >> i) & 1 == 1)
            .collect();

        if selected_providers.is_empty() {
            // Fallback: use all providers
            return self.create_uniform_plan(chunks);
        }

        // Distribute chunks among selected providers
        let mut assignments: Vec<(usize, Vec<u64>)> = Vec::new();
        let chunks_per_provider = chunks.len() / selected_providers.len().max(1);

        for (i, &provider_id) in selected_providers.iter().enumerate() {
            let start = i * chunks_per_provider;
            let end = if i == selected_providers.len() - 1 {
                chunks.len()
            } else {
                (i + 1) * chunks_per_provider
            };

            let provider_chunks: Vec<u64> = chunks[start..end].to_vec();
            assignments.push((provider_id, provider_chunks));
        }

        // Estimate time
        let estimated_time = self.estimate_time(&assignments);
        let score = 1.0 / (1.0 + self.problem_cost(best_config));

        DownloadPlan {
            assignments,
            estimated_time,
            score,
        }
    }

    fn create_uniform_plan(&self, chunks: &[u64]) -> DownloadPlan {
        let n = self.providers.len().max(1);
        let chunks_per_provider = chunks.len() / n;

        let assignments: Vec<(usize, Vec<u64>)> = (0..n)
            .map(|i| {
                let start = i * chunks_per_provider;
                let end = if i == n - 1 {
                    chunks.len()
                } else {
                    (i + 1) * chunks_per_provider
                };
                (i, chunks[start..end].to_vec())
            })
            .collect();

        let estimated_time = self.estimate_time(&assignments);

        DownloadPlan {
            assignments,
            estimated_time,
            score: 0.5,
        }
    }

    fn estimate_time(&self, assignments: &[(usize, Vec<u64>)]) -> f64 {
        let mut max_time: f64 = 0.0;

        for (provider_id, chunks) in assignments {
            if let Some(provider) = self.providers.get(*provider_id) {
                // Assume 64KB per chunk
                let bytes = chunks.len() as f64 * 65536.0;
                let time = bytes / provider.estimated_speed.max(1.0);
                max_time = max_time.max(time);
            }
        }

        max_time
    }

    /// Optimize QAOA parameters using gradient-free optimization
    pub fn optimize_parameters(&mut self, chunks: &[u64], rng: &mut impl Rng, iterations: usize) {
        let mut best_gamma = self.gamma.clone();
        let mut best_beta = self.beta.clone();
        let mut best_score = 0.0;

        for _ in 0..iterations {
            // Random perturbation
            self.gamma = best_gamma
                .iter()
                .map(|&g| (g + rng.gen_range(-0.1..0.1)).clamp(0.0, std::f64::consts::PI))
                .collect();
            self.beta = best_beta
                .iter()
                .map(|&b| (b + rng.gen_range(-0.1..0.1)).clamp(0.0, std::f64::consts::PI))
                .collect();

            let plan = self.optimize(chunks, rng);

            if plan.score > best_score {
                best_score = plan.score;
                best_gamma = self.gamma.clone();
                best_beta = self.beta.clone();
            }
        }

        self.gamma = best_gamma;
        self.beta = best_beta;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_qaoa_optimizer() {
        let mut optimizer = QAOAOptimizer::new(4, 2);
        let mut rng = rand::thread_rng();

        // Set up providers with different characteristics
        optimizer.update_provider(0, 2_000_000.0, 0.2, 0.95); // Fast, low load
        optimizer.update_provider(1, 500_000.0, 0.8, 0.90);   // Slow, high load
        optimizer.update_provider(2, 1_500_000.0, 0.3, 0.85); // Medium
        optimizer.update_provider(3, 1_000_000.0, 0.5, 0.70); // Medium, less reliable

        let chunks: Vec<u64> = (0..100).collect();
        let plan = optimizer.optimize(&chunks, &mut rng);

        // Should prefer provider 0 (best metrics)
        assert!(!plan.assignments.is_empty());
        println!("Plan: {:?}", plan);
    }

    #[test]
    fn test_parameter_optimization() {
        let mut optimizer = QAOAOptimizer::new(3, 2);
        let mut rng = rand::thread_rng();

        optimizer.update_provider(0, 2_000_000.0, 0.1, 0.95);
        optimizer.update_provider(1, 500_000.0, 0.9, 0.50);
        optimizer.update_provider(2, 1_000_000.0, 0.5, 0.80);

        let chunks: Vec<u64> = (0..50).collect();

        let plan_before = optimizer.optimize(&chunks, &mut rng);
        optimizer.optimize_parameters(&chunks, &mut rng, 50);
        let plan_after = optimizer.optimize(&chunks, &mut rng);

        println!("Score before: {}, after: {}", plan_before.score, plan_after.score);
    }
}
