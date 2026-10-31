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
mod cancellation;
mod resource_limits;
mod supervised;
mod supervised_error;
mod supervision;

pub use cancellation::Cancellation;
pub use error::ProcessError;
pub use limits::{Captured, Limits, Outcome, Overflow, Stream};
pub use replace::replace_process;
pub use resource_limits::{CoreDumpLimit, CpuLimit, DescriptorLimit, ResourceLimits};
pub use run::{run_bounded, run_limited};
pub use supervised::run_supervised;
pub use supervised_error::SupervisedError;
pub use supervision::{GroupRssLimit, Supervision};
