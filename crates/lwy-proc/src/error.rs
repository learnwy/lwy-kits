use std::time::Duration;

#[derive(Debug, thiserror::Error)]
pub enum ProcessError {
    #[error("process I/O failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("process timed out after {0:?}")]
    TimedOut(Duration),
    #[error("process worker panicked")]
    WorkerPanicked,
}
