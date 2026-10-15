use std::time::Duration;

use crate::Stream;

/// Why a bounded process run or a process replacement failed.
#[derive(Debug, thiserror::Error)]
pub enum ProcessError {
    /// The process could not be started (missing program, permissions); nothing ran.
    #[error("process could not start: {0}")]
    Spawn(std::io::Error),
    /// Feeding, draining, waiting for, or replacing the process failed.
    #[error("process I/O failed: {0}")]
    Io(#[from] std::io::Error),
    /// The process did not finish within the given timeout; it was killed and reaped.
    #[error("process timed out after {0:?}")]
    TimedOut(Duration),
    /// The worker thread that drives the process panicked.
    #[error("process worker panicked")]
    WorkerPanicked,
    /// A stream passed the cap where complete output was required: either the caller asked for
    /// complete output ([`crate::run_bounded`], [`crate::Outcome::into_complete_output`]) and the
    /// process ran to completion, or [`crate::Overflow::Terminate`] ended the process group.
    #[error("process {stream} exceeded {limit} bytes ({dropped} more dropped)")]
    OutputExceeded {
        /// The stream that overflowed.
        stream: Stream,
        /// The per-stream cap.
        limit: usize,
        /// Bytes read past the cap and discarded (a lower bound under `Overflow::Terminate`).
        dropped: u64,
    },
}
