//! Process lifecycle adapters for bounded commands and foreground services.
//!
//! The host builds the `std::process::Command` (argv, environment, cwd, stderr policy) and
//! passes it in; this crate owns only feeding input, draining output, timeouts, and cleanup.

#![deny(missing_docs)]

mod error;
mod replace;
mod run;

pub use error::ProcessError;
pub use replace::replace_process;
pub use run::run_bounded;
