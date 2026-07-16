//! Randomness capability protocols — seeded simulation and secure entropy are separate.

mod protocol;
mod seeded;
mod source;

pub use protocol::{RandomSourceProtocol, SecureEntropyProtocol};
pub use seeded::{ChoiceStream, SeededRandom};
pub use source::{RandomSource, SecureEntropy};
