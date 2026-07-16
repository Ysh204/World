use crate::error::ProcessError;
use crate::process::{ChildProcess, ProcessSpawner, SpawnOptions};
use bytes::Bytes;
use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct SimulatedProcessSpawner {
    outputs: HashMap<String, (i32, Bytes)>,
}

impl SimulatedProcessSpawner {
    pub fn stub(mut self, binary: impl Into<String>, exit: i32, stdout: impl Into<Bytes>) -> Self {
        self.outputs
            .insert(binary.into(), (exit, stdout.into()));
        self
    }
}

impl ProcessSpawner for SimulatedProcessSpawner {
    type Child = SimulatedChild;

    async fn spawn(
        &self,
        binary: &str,
        _options: SpawnOptions,
    ) -> Result<Self::Child, ProcessError> {
        match self.outputs.get(binary) {
            Some((code, out)) => Ok(SimulatedChild {
                exit: *code,
                stdout: out.clone(),
                waited: false,
            }),
            None => Err(ProcessError::NotAllowed(binary.to_string())),
        }
    }
}

pub struct SimulatedChild {
    exit: i32,
    stdout: Bytes,
    waited: bool,
}

impl ChildProcess for SimulatedChild {
    async fn wait(&mut self) -> Result<i32, ProcessError> {
        self.waited = true;
        Ok(self.exit)
    }

    async fn stdout(&mut self) -> Result<Bytes, ProcessError> {
        Ok(self.stdout.clone())
    }

    async fn kill(&mut self) -> Result<(), ProcessError> {
        Ok(())
    }
}
