use std::time::Duration;

/// Why a bounded process run or a process replacement failed.
#[derive(Debug, thiserror::Error)]
pub enum ProcessError {
    /// Spawning, feeding, draining, or replacing the process failed.
    #[error("process I/O failed: {0}")]
    Io(#[from] std::io::Error),
    /// The process did not finish within the given timeout; it was killed and reaped.
    #[error("process timed out after {0:?}")]
    TimedOut(Duration),
    /// The worker thread that drives the process panicked.
    #[error("process worker panicked")]
    WorkerPanicked,
}
