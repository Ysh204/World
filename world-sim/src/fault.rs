use world_random::ChoiceStream;

/// Seeded fault injection policy for simulation.
#[derive(Debug, Clone)]
pub struct FaultPolicy {
    pub drop_probability: f64,
    pub delay_ms: u64,
}

impl FaultPolicy {
    pub fn none() -> Self {
        Self {
            drop_probability: 0.0,
            delay_ms: 0,
        }
    }

    pub fn unreliable() -> Self {
        Self {
            drop_probability: 0.1,
            delay_ms: 50,
        }
    }

    pub fn should_drop(&self, choices: &mut ChoiceStream, label: &str) -> bool {
        choices.bool(label, self.drop_probability)
    }
}
