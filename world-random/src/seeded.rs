use crate::source::RandomSource;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use std::time::Duration;

/// Splittable, labeled deterministic random streams.
#[derive(Debug, Clone)]
pub struct SeededRandom {
    rng: ChaCha8Rng,
}

impl SeededRandom {
    pub fn from_seed(seed: u64) -> Self {
        Self {
            rng: ChaCha8Rng::seed_from_u64(seed),
        }
    }

    /// Derive an independent stream labeled for a specific purpose.
    ///
    /// Unrelated code changes won't perturb unrelated random decisions.
    pub fn derive(&self, label: &str) -> Self {
        use rand::RngCore;
        let mut hasher = ChaCha8Rng::seed_from_u64(0);
        let mut label_bytes = label.as_bytes().to_vec();
        label_bytes.push(0);
        hasher.fill_bytes(&mut label_bytes);
        let seed = u64::from_le_bytes(label_bytes[..8].try_into().unwrap());
        let mut combined = [0u8; 32];
        combined[..8].copy_from_slice(&self.rng.clone().next_u64().to_le_bytes());
        combined[8..16].copy_from_slice(&seed.to_le_bytes());
        Self {
            rng: ChaCha8Rng::from_seed(combined),
        }
    }

    pub fn branch(&self, label: &str) -> ChoiceStream {
        ChoiceStream {
            random: self.derive(label),
        }
    }
}

impl RandomSource for SeededRandom {
    fn fill(&mut self, output: &mut [u8]) {
        use rand::RngCore;
        self.rng.fill_bytes(output);
    }
}

/// Labeled choice stream for simulation nondeterminism.
#[derive(Debug, Clone)]
pub struct ChoiceStream {
    random: SeededRandom,
}

impl ChoiceStream {
    pub fn choose<'a, T>(&mut self, label: &str, options: &'a [T]) -> Option<&'a T> {
        if options.is_empty() {
            return None;
        }
        let mut stream = self.random.derive(label);
        let index = (stream.u64() as usize) % options.len();
        options.get(index)
    }

    pub fn bool(&mut self, label: &str, probability: f64) -> bool {
        let mut stream = self.random.derive(label);
        let threshold = (probability.clamp(0.0, 1.0) * u64::MAX as f64) as u64;
        stream.u64() <= threshold
    }

    pub fn duration(&mut self, label: &str, range: std::ops::Range<Duration>) -> Duration {
        let mut stream = self.random.derive(label);
        stream.duration(range)
    }

    pub fn inner_mut(&mut self) -> &mut SeededRandom {
        &mut self.random
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derive_is_stable() {
        let root = SeededRandom::from_seed(42);
        let mut a = root.derive("retry");
        let mut b = root.derive("retry");
        assert_eq!(a.u64(), b.u64());
    }

    #[test]
    fn different_labels_differ() {
        let root = SeededRandom::from_seed(42);
        let mut retry = root.derive("retry");
        let mut election = root.derive("election");
        assert_ne!(retry.u64(), election.u64());
    }
}
