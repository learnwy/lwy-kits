use crate::Stream;

/// Why a supervised run failed. Display text never includes command or captured output bytes.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum SupervisedError {
    /// The supplied options cannot represent the requested finite controls.
    #[error("invalid process supervision options")]
    InvalidOptions,
    /// This platform has no verified implementation of all requested controls; nothing ran.
    #[error("process supervision is unsupported on this platform")]
    UnsupportedControl,
    /// Pre-spawn platform preparation failed; nothing ran.
    #[error("process supervision setup failed")]
    Setup(#[source] std::io::Error),
    /// Starting the child, including its fixed pre-exec resource setup, failed.
    #[error("supervised process could not start")]
    Spawn(#[source] std::io::Error),
    /// Feeding, capturing, polling or observing the child failed.
    #[error("supervised process I/O failed")]
    Io(#[source] std::io::Error),
    /// A holder of the cancellation handle cancelled the run.
    #[error("supervised process cancelled")]
    Cancelled,
    /// The host's absolute deadline was reached.
    #[error("supervised process deadline exceeded")]
    DeadlineExceeded,
    /// A captured stream exceeded its independently supplied limit; no prefix is accepted.
    #[error("supervised process output limit exceeded")]
    OutputExceeded {
        /// Which captured stream exceeded its cap.
        stream: Stream,
        /// The supplied limit in bytes.
        limit: usize,
    },
    /// A numeric group sample exceeded its RSS kill threshold.
    #[error("supervised process group RSS threshold exceeded")]
    GroupRssExceeded {
        /// The supplied kill threshold, in bytes.
        limit_bytes: u64,
        /// The sampled group sum, which can overshoot substantially.
        observed_bytes: u64,
    },
    /// A mandatory RSS sample failed; the run fails closed.
    #[error("supervised process monitor failed")]
    MonitorFailed(#[source] std::io::Error),
    /// The owned worker unwound. Its child guard performs cleanup during unwinding.
    #[error("supervised process worker panicked")]
    WorkerPanicked,
    /// Signalling or direct-child reaping failed; cleanup success must not be claimed.
    #[error("supervised process cleanup failed")]
    CleanupFailed {
        /// The original failure, if cleanup followed a failed operation.
        cause: Option<Box<SupervisedError>>,
        /// The OS cleanup error; never contains captured output.
        #[source]
        source: std::io::Error,
    },
}
