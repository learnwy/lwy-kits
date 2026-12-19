use crate::ProcessError;
use std::convert::Infallible;
use std::process::Command;

/// Replace the current process with a foreground service, keeping its PID and signal owner.
///
/// The caller supplies argv, cwd, environment, and stderr policy. `input` becomes stdin as an
/// anonymous file at offset zero, so the replacement needs no parent thread to feed a pipe.
/// Stdout is inherited for the service manager. This function returns only when replacement
/// fails.
#[cfg(unix)]
pub fn replace_process(mut command: Command, input: &[u8]) -> Result<Infallible, ProcessError> {
    use std::io::{Seek, Write};
    use std::os::unix::process::CommandExt;
    use std::process::Stdio;

    let mut context = tempfile::tempfile()?;
    context.write_all(input)?;
    context.rewind()?;
    command.stdin(Stdio::from(context)).stdout(Stdio::inherit());
    #[expect(
        clippy::disallowed_methods,
        reason = "lwy-proc owns process replacement for foreground services"
    )]
    let failure = command.exec();
    Err(failure.into())
}

/// Process replacement is unavailable off Unix; this always returns an unsupported I/O error.
#[cfg(not(unix))]
pub fn replace_process(_command: Command, _input: &[u8]) -> Result<Infallible, ProcessError> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "foreground package services require Unix process replacement",
    )
    .into())
}
