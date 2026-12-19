use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use crate::supervisor::supervised::{check_stop, owner::Owner, pipes::Pipes, platform};
use crate::{Cancellation, SupervisedError, Supervision};

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stage {
    Setup,
    Registration,
    Monitor,
    Io,
    Unwind,
}

#[derive(Default)]
pub(super) struct Hooks {
    #[cfg(test)]
    fault: Option<Stage>,
    #[cfg(test)]
    pid: Option<std::sync::Arc<std::sync::atomic::AtomicI32>>,
    #[cfg(test)]
    cancel: Option<(Stage, Cancellation)>,
    #[cfg(test)]
    ready: Option<std::path::PathBuf>,
}

impl Hooks {
    fn spawned(&self, _pid: libc::pid_t) {
        #[cfg(test)]
        if let Some(pid) = &self.pid {
            pid.store(_pid, std::sync::atomic::Ordering::Release);
        }
        #[cfg(test)]
        if let Some(ready) = &self.ready {
            let until = Instant::now() + Duration::from_secs(2);
            let descendant = loop {
                if let Ok(text) = std::fs::read_to_string(ready) {
                    if let Ok(pid) = text.parse::<libc::pid_t>() {
                        break pid;
                    }
                }
                assert!(Instant::now() < until, "synthetic descendant did not start");
                std::thread::sleep(Duration::from_millis(5));
            };
            assert_eq!(unsafe { libc::getpgid(_pid) }, _pid);
            assert_eq!(unsafe { libc::getpgid(descendant) }, _pid);
        }
    }

    fn check(&self, _stage: Stage) -> Result<(), SupervisedError> {
        #[cfg(test)]
        match &self.cancel {
            Some((stage, cancellation)) if *stage == _stage => cancellation.cancel(),
            _ => {}
        }
        #[cfg(test)]
        if self.fault == Some(_stage) {
            if _stage == Stage::Unwind {
                panic!("injected supervised worker unwind");
            }
            return Err(match _stage {
                Stage::Monitor => SupervisedError::MonitorFailed(std::io::ErrorKind::Other.into()),
                Stage::Io => SupervisedError::Io(std::io::ErrorKind::Other.into()),
                _ => SupervisedError::Setup(std::io::ErrorKind::Other.into()),
            });
        }
        Ok(())
    }
}

pub(super) fn execute(
    mut command: Command,
    input: &[u8],
    supervision: Supervision,
    cancellation: Cancellation,
    hooks: Hooks,
) -> Result<Output, SupervisedError> {
    platform::prepare(&mut command, supervision.resources)?;
    check_stop(supervision, &cancellation)?;
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[expect(
        clippy::disallowed_methods,
        reason = "lwy-proc owns supervised process spawning"
    )]
    let child = command.spawn().map_err(SupervisedError::Spawn)?;
    let mut owner = Owner::new(child);
    // Keep the owner outside this unwind boundary, so even an unwinding drive can report
    // cleanup failure through the ordinary Result path after its pipe values have dropped.
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        hooks.spawned(owner.pid());
        drive(&mut owner, input, supervision, &cancellation, &hooks)
    }))
    .unwrap_or(Err(SupervisedError::WorkerPanicked));
    result.map_err(|error| owner.fail(error))
}

fn drive(
    owner: &mut Owner,
    input: &[u8],
    supervision: Supervision,
    cancellation: &Cancellation,
    hooks: &Hooks,
) -> Result<Output, SupervisedError> {
    hooks.check(Stage::Setup)?;
    let mut pipes = Pipes::new(
        &mut owner.child,
        supervision.stdout_limit,
        supervision.stderr_limit,
    )
    .map_err(SupervisedError::Io)?;
    hooks.check(Stage::Registration)?;
    hooks.check(Stage::Unwind)?;
    let mut status = None;
    let mut next_sample = Instant::now();
    loop {
        check_stop(supervision, cancellation)?;
        // Observe, but do not reap, until every final group signal is complete.
        if status.is_none() && owner.exited().map_err(SupervisedError::Io)? {
            status = Some(
                owner
                    .finish()
                    .map_err(|source| SupervisedError::CleanupFailed {
                        cause: None,
                        source,
                    })?,
            );
        }
        match (status, supervision.group_rss) {
            (None, Some(limit)) if Instant::now() >= next_sample => {
                hooks.check(Stage::Monitor)?;
                let observed_bytes =
                    platform::group_rss(owner.pid()).map_err(SupervisedError::MonitorFailed)?;
                if observed_bytes > limit.max_bytes {
                    return Err(SupervisedError::GroupRssExceeded {
                        limit_bytes: limit.max_bytes,
                        observed_bytes,
                    });
                }
                next_sample = Instant::now()
                    .checked_add(limit.sample_interval)
                    .unwrap_or(supervision.deadline)
                    .min(supervision.deadline);
            }
            _ => {}
        }
        hooks.check(Stage::Io)?;
        pipes.step(input)?;
        match status {
            Some(status) if pipes.drained() => {
                check_stop(supervision, cancellation)?;
                let (stdout, stderr) = pipes.output();
                return Ok(Output {
                    status,
                    stdout,
                    stderr,
                });
            }
            _ => {}
        }
        // At most 10ms of idle wait between cancellation/leader checks; kernel work and
        // scheduling may delay checks. No independent per-invocation timeout is restarted.
        let mut wait = supervision
            .deadline
            .saturating_duration_since(Instant::now())
            .min(Duration::from_millis(10));
        if status.is_none() && supervision.group_rss.is_some() {
            wait = wait.min(next_sample.saturating_duration_since(Instant::now()));
        }
        pipes.poll(wait).map_err(SupervisedError::Io)?;
    }
}
