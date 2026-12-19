use std::process::{Command, Output};

use crate::{Cancellation, SupervisedError, Supervision};

#[cfg(target_os = "macos")]
mod driver;
#[cfg(target_os = "macos")]
mod owner;
#[cfg(target_os = "macos")]
mod pipes;
#[cfg(target_os = "macos")]
mod platform;

/// Run with an absolute deadline, cancellation, separate output caps and mandatory controls.
///
/// Currently supported on macOS. Other platforms fail before spawning. The host owns argv,
/// environment, cwd and containment; this entry overrides all stdio with owned pipes. Empty
/// input supplies EOF. Inherited descriptors other than standard streams are excluded at exec.
/// A nonzero exit remains an [`Output`]; overflow never returns a truncated prefix.
///
/// The owned process group is killed before the direct child is reaped, including after normal
/// leader exit. Hosts must not reap this child's status or ignore SIGCHLD. Descendants that
/// deliberately leave the group need host containment. Resource limits are per-process and
/// inherited, except the explicitly sampled group RSS threshold. No retries occur.
///
/// The child guard cleans up during ordinary errors and worker unwinding, not process abort,
/// SIGKILL of the host, or power loss. Do not add caller pre-exec callbacks to the command:
/// only this owner's fixed, allocation-free child setup is part of the supervised contract.
pub fn run_supervised(
    command: Command,
    input: &[u8],
    supervision: Supervision,
    cancellation: Cancellation,
) -> Result<Output, SupervisedError> {
    check_stop(supervision, &cancellation)?;
    #[cfg(target_os = "macos")]
    {
        std::thread::scope(|scope| {
            std::thread::Builder::new()
                .name("lwy-proc-supervised".into())
                .spawn_scoped(scope, move || {
                    driver::execute(
                        command,
                        input,
                        supervision,
                        cancellation,
                        Default::default(),
                    )
                })
                .map_err(SupervisedError::Setup)?
                .join()
                .map_err(|_| SupervisedError::WorkerPanicked)?
        })
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (command, input);
        Err(SupervisedError::UnsupportedControl)
    }
}

fn check_stop(
    supervision: Supervision,
    cancellation: &Cancellation,
) -> Result<(), SupervisedError> {
    if cancellation.is_cancelled() {
        return Err(SupervisedError::Cancelled);
    }
    if supervision.deadline <= std::time::Instant::now() {
        return Err(SupervisedError::DeadlineExceeded);
    }
    Ok(())
}
