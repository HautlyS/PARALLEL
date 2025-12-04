//! Quantum state vector implementation

use crate::Complex;
use rand::Rng;
#[cfg(feature = "native")]
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

/// Quantum state vector |ψ⟩ = Σ αᵢ|i⟩
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StateVector {
    amplitudes: Vec<Complex>,
}

impl StateVector {
    /// Create zero state
    pub fn new(size: usize) -> Self {
        Self {
            amplitudes: vec![Complex::ZERO; size],
        }
    }

    /// Create uniform superposition |+⟩^⊗n
    pub fn uniform(size: usize) -> Self {
        let amp = Complex::new(1.0 / (size as f64).sqrt(), 0.0);
        Self {
            amplitudes: vec![amp; size],
        }
    }

    /// Create computational basis state |i⟩
    pub fn basis(size: usize, index: usize) -> Self {
        let mut sv = Self::new(size);
        if index < size {
            sv.amplitudes[index] = Complex::ONE;
        }
        sv
    }

    /// Create from probabilities (real amplitudes only)
    pub fn from_probabilities(probs: &[f64]) -> Self {
        let amplitudes: Vec<Complex> = probs
            .iter()
            .map(|&p| Complex::new(p.sqrt(), 0.0))
            .collect();
        let mut sv = Self { amplitudes };
        sv.normalize();
        sv
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.amplitudes.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.amplitudes.is_empty()
    }

    #[inline]
    pub fn get(&self, index: usize) -> Option<&Complex> {
        self.amplitudes.get(index)
    }

    #[inline]
    pub fn get_mut(&mut self, index: usize) -> Option<&mut Complex> {
        self.amplitudes.get_mut(index)
    }

    /// Get probability |αᵢ|² for state |i⟩
    #[inline]
    pub fn probability(&self, index: usize) -> f64 {
        self.amplitudes
            .get(index)
            .map(|a| a.magnitude_squared())
            .unwrap_or(0.0)
    }

    /// Get all probabilities
    pub fn probabilities(&self) -> Vec<f64> {
        self.amplitudes
            .iter()
            .map(|a| a.magnitude_squared())
            .collect()
    }

    /// Normalize state vector (Σ|αᵢ|² = 1)
    pub fn normalize(&mut self) {
        let norm_sq: f64 = self.amplitudes.iter().map(|a| a.magnitude_squared()).sum();
        if norm_sq > 0.0 {
            let factor = 1.0 / norm_sq.sqrt();
            for amp in &mut self.amplitudes {
                *amp = *amp * factor;
            }
        }
    }

    /// Parallel normalization for large vectors
    #[cfg(feature = "native")]
    pub fn normalize_parallel(&mut self) {
        let norm_sq: f64 = self
            .amplitudes
            .par_iter()
            .map(|a| a.magnitude_squared())
            .sum();
        if norm_sq > 0.0 {
            let factor = 1.0 / norm_sq.sqrt();
            self.amplitudes.par_iter_mut().for_each(|amp| {
                *amp = *amp * factor;
            });
        }
    }

    /// Parallel normalization for large vectors (WASM fallback - uses sequential)
    #[cfg(not(feature = "native"))]
    pub fn normalize_parallel(&mut self) {
        self.normalize();
    }

    /// Sample index according to probability distribution
    pub fn sample(&self, rng: &mut impl Rng) -> usize {
        let probs = self.probabilities();
        let total: f64 = probs.iter().sum();
        if total == 0.0 {
            return 0;
        }

        let mut threshold = rng.gen::<f64>() * total;
        for (i, &prob) in probs.iter().enumerate() {
            threshold -= prob;
            if threshold <= 0.0 {
                return i;
            }
        }
        probs.len().saturating_sub(1)
    }

    /// Sample multiple indices without replacement
    pub fn sample_k(&self, k: usize, rng: &mut impl Rng) -> Vec<usize> {
        let mut probs = self.probabilities();
        let mut results = Vec::with_capacity(k);

        for _ in 0..k {
            let total: f64 = probs.iter().sum();
            if total == 0.0 {
                break;
            }

            let mut threshold = rng.gen::<f64>() * total;
            for (i, prob) in probs.iter_mut().enumerate() {
                threshold -= *prob;
                if threshold <= 0.0 {
                    results.push(i);
                    *prob = 0.0; // Remove from future sampling
                    break;
                }
            }
        }
        results
    }

    /// Apply phase rotation: |i⟩ → e^(iφᵢ)|i⟩
    pub fn apply_phase(&mut self, phases: &[f64]) {
        for (amp, &phase) in self.amplitudes.iter_mut().zip(phases.iter()) {
            *amp = *amp * Complex::exp_i(phase);
        }
    }

    /// Grover oracle: flip phase of marked states
    pub fn grover_oracle(&mut self, marked: &[usize]) {
        for &idx in marked {
            if let Some(amp) = self.amplitudes.get_mut(idx) {
                *amp = -*amp;
            }
        }
    }

    /// Grover diffusion operator (inversion about mean)
    pub fn grover_diffusion(&mut self) {
        let n = self.amplitudes.len() as f64;
        let mean = self.amplitudes.iter().fold(Complex::ZERO, |acc, &a| acc + a) * (1.0 / n);

        for amp in &mut self.amplitudes {
            *amp = mean * 2.0 - *amp;
        }
    }

    /// Single Grover iteration (oracle + diffusion)
    pub fn grover_iterate(&mut self, marked: &[usize]) {
        self.grover_oracle(marked);
        self.grover_diffusion();
    }

    /// Apply custom operator (matrix-vector multiplication)
    pub fn apply_operator(&mut self, operator: &[Vec<Complex>]) {
        let n = self.amplitudes.len();
        let mut new_amps = vec![Complex::ZERO; n];

        for (i, row) in operator.iter().enumerate().take(n) {
            for (j, &op_elem) in row.iter().enumerate().take(n) {
                new_amps[i] += op_elem * self.amplitudes[j];
            }
        }
        self.amplitudes = new_amps;
    }

    /// Hadamard transform (parallel for large vectors)
    pub fn hadamard(&mut self) {
        let n = self.amplitudes.len();
        if n == 0 || (n & (n - 1)) != 0 {
            return; // Must be power of 2
        }

        let log_n = (n as f64).log2() as usize;
        let factor = 1.0 / (2.0_f64).sqrt();

        for stage in 0..log_n {
            let block_size = 1 << (stage + 1);
            let half_block = block_size / 2;

            for block_start in (0..n).step_by(block_size) {
                for i in 0..half_block {
                    let idx1 = block_start + i;
                    let idx2 = block_start + i + half_block;

                    let a = self.amplitudes[idx1];
                    let b = self.amplitudes[idx2];

                    self.amplitudes[idx1] = (a + b) * factor;
                    self.amplitudes[idx2] = (a - b) * factor;
                }
            }
        }
    }
}

impl std::ops::Index<usize> for StateVector {
    type Output = Complex;
    fn index(&self, index: usize) -> &Self::Output {
        &self.amplitudes[index]
    }
}

impl std::ops::IndexMut<usize> for StateVector {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.amplitudes[index]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_uniform_normalization() {
        let sv = StateVector::uniform(4);
        let total: f64 = sv.probabilities().iter().sum();
        assert!((total - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_grover_amplification() {
        let mut sv = StateVector::uniform(8);
        let marked = vec![3]; // Target state

        // Multiple Grover iterations
        for _ in 0..2 {
            sv.grover_iterate(&marked);
        }

        // Marked state should have higher probability
        let prob_marked = sv.probability(3);
        let prob_other = sv.probability(0);
        assert!(prob_marked > prob_other);
    }

    #[test]
    fn test_sampling() {
        let sv = StateVector::basis(4, 2);
        let mut rng = rand::thread_rng();
        
        // Should always sample index 2
        for _ in 0..10 {
            assert_eq!(sv.sample(&mut rng), 2);
        }
    }
}
