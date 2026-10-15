//! Process lifecycle adapters for bounded commands and foreground services.
//!
//! The host builds the `std::process::Command` (argv, environment, cwd, stderr policy) and
//! passes it in; this crate owns only feeding input, draining output, timeouts, output caps,
//! and cleanup. It is the one place lwy programs execute a subprocess: the shared Clippy
//! configuration disallows `Command::{output, status, spawn}` and `CommandExt::exec` elsewhere.

#![deny(missing_docs)]

mod error;
mod limits;
mod replace;
mod run;

pub use error::ProcessError;
pub use limits::{Captured, Limits, Outcome, Overflow, Stream};
pub use replace::replace_process;
pub use run::{run_bounded, run_limited};
