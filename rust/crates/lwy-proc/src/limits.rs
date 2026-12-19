use std::process::{ExitStatus, Output};
use std::time::Duration;

use crate::ProcessError;

/// The bounds of one subprocess run: a wall-clock timeout, a per-stream output cap, what
/// happens past the cap, and how the process group is ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    timeout: Duration,
    max_output_bytes: usize,
    overflow: Overflow,
    termination_grace: Option<Duration>,
}

/// What a run does when a stream passes the cap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Overflow {
    /// Keep draining (so the child never blocks on a full pipe) and drop the excess; the child
    /// runs on to its exit or timeout and the [`Outcome`] counts what was dropped.
    Drain,
    /// End the process group at once and fail the run with [`ProcessError::OutputExceeded`].
    Terminate,
}

impl Limits {
    /// The per-stream cap [`Limits::new`] applies: 64 MiB each for stdout and stderr.
    pub const DEFAULT_MAX_OUTPUT_BYTES: usize = 64 * 1024 * 1024;

    /// Limits with `timeout`, the default per-stream output cap, [`Overflow::Drain`], and an
    /// immediate `SIGKILL` when the run is ended early.
    pub fn new(timeout: Duration) -> Self {
        Self {
            timeout,
            max_output_bytes: Self::DEFAULT_MAX_OUTPUT_BYTES,
            overflow: Overflow::Drain,
            termination_grace: None,
        }
    }

    /// The same limits with a per-stream cap of `bytes` (each of stdout and stderr).
    #[must_use]
    pub fn with_max_output_bytes(self, bytes: usize) -> Self {
        Self {
            max_output_bytes: bytes,
            ..self
        }
    }

    /// The same limits with `overflow` as the policy past the cap.
    #[must_use]
    pub fn with_overflow(self, overflow: Overflow) -> Self {
        Self { overflow, ..self }
    }

    /// The same limits, but ending a run early sends the process group `SIGTERM` first and
    /// `SIGKILL` only after `grace` (on Unix; elsewhere the child is killed at once).
    #[must_use]
    pub fn with_termination_grace(self, grace: Duration) -> Self {
        Self {
            termination_grace: Some(grace),
            ..self
        }
    }

    /// The wall-clock timeout.
    pub fn timeout(&self) -> Duration {
        self.timeout
    }

    /// The most bytes kept from each captured stream.
    pub fn max_output_bytes(&self) -> usize {
        self.max_output_bytes
    }

    /// The policy past the cap.
    pub fn overflow(&self) -> Overflow {
        self.overflow
    }

    /// The `SIGTERM`-to-`SIGKILL` grace when a run is ended early, if any.
    pub fn termination_grace(&self) -> Option<Duration> {
        self.termination_grace
    }
}

/// Which captured stream an outcome refers to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stream {
    /// The child's standard output.
    Stdout,
    /// The child's standard error.
    Stderr,
}

impl std::fmt::Display for Stream {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Stdout => "stdout",
            Self::Stderr => "stderr",
        })
    }
}

/// One captured stream: the kept prefix and how many later bytes were drained and dropped.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Captured {
    /// The first bytes of the stream, at most the cap.
    pub bytes: Vec<u8>,
    /// Bytes read past the cap and discarded; zero when the stream fit.
    pub dropped: u64,
}

impl Captured {
    /// Whether bytes past the cap were dropped.
    pub fn is_truncated(&self) -> bool {
        self.dropped > 0
    }
}

/// A finished run: the exit status and both captured streams with their truncation.
#[derive(Debug, Clone)]
pub struct Outcome {
    /// The child's exit status; a nonzero exit is an outcome, not an error.
    pub status: ExitStatus,
    /// Captured stdout.
    pub stdout: Captured,
    /// Captured stderr (empty unless the caller piped it).
    pub stderr: Captured,
    /// The per-stream cap that applied.
    pub max_output_bytes: usize,
}

impl Outcome {
    /// Whether either stream was truncated at the cap.
    pub fn is_truncated(&self) -> bool {
        self.stdout.is_truncated() || self.stderr.is_truncated()
    }

    /// The complete output, or [`ProcessError::OutputExceeded`] when a stream was truncated.
    pub fn into_complete_output(self) -> Result<Output, ProcessError> {
        for (stream, captured) in [
            (Stream::Stdout, &self.stdout),
            (Stream::Stderr, &self.stderr),
        ] {
            if captured.is_truncated() {
                return Err(ProcessError::OutputExceeded {
                    stream,
                    limit: self.max_output_bytes,
                    dropped: captured.dropped,
                });
            }
        }
        Ok(Output {
            status: self.status,
            stdout: self.stdout.bytes,
            stderr: self.stderr.bytes,
        })
    }
}
