//! Framework-managed task scope for coordinated execution domains.
//!
//! Child tasks receive explicit task identifiers for journal correlation.

use std::future::Future;
use world_core::id::LogicalTaskId;

/// Framework-managed task scope for coordinated execution domains.
#[derive(Debug, Default)]
pub struct TaskScope {
    next_task_id: u64,
}

impl TaskScope {
    pub fn new() -> Self {
        Self { next_task_id: 1 }
    }

    pub fn alloc_task_id(&mut self) -> LogicalTaskId {
        let id = self.next_task_id;
        self.next_task_id += 1;
        LogicalTaskId(id)
    }

    /// Spawn a scoped async task under this scope.
    pub fn spawn<F, T>(&mut self, future: F) -> ScopedTask<T>
    where
        F: Future<Output = T> + Send + 'static,
        T: Send + 'static,
    {
        let task_id = self.alloc_task_id();
        ScopedTask {
            task_id,
            handle: tokio::spawn(future),
        }
    }
}

/// Handle to a scoped task with its logical task id.
pub struct ScopedTask<T> {
    pub task_id: LogicalTaskId,
    handle: tokio::task::JoinHandle<T>,
}

impl<T> ScopedTask<T> {
    pub async fn join(self) -> Result<T, tokio::task::JoinError> {
        self.handle.await
    }
}
