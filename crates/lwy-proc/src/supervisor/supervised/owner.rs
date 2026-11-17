use std::io;
use std::process::{Child, ExitStatus};

use crate::SupervisedError;

/// Keeps the group leader waitable until the last group signal, reserving its PID/PGID.
pub(super) struct Owner {
    pub child: Child,
    armed: bool,
}

impl Owner {
    pub fn new(child: Child) -> Self {
        Self { child, armed: true }
    }

    pub fn pid(&self) -> libc::pid_t {
        self.child.id() as libc::pid_t
    }

    pub fn exited(&self) -> io::Result<bool> {
        // SAFETY: zero is valid for siginfo_t and waitid writes only this local value.
        let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
        loop {
            // SAFETY: this direct child belongs to us. WNOWAIT preserves its PID reservation.
            let result = unsafe {
                libc::waitid(
                    libc::P_PID,
                    self.child.id(),
                    &mut info,
                    libc::WEXITED | libc::WNOHANG | libc::WNOWAIT,
                )
            };
            if result == 0 {
                return Ok(info.si_pid != 0);
            }
            let error = io::Error::last_os_error();
            if error.kind() != io::ErrorKind::Interrupted {
                return Err(error);
            }
        }
    }

    pub fn finish(&mut self) -> io::Result<ExitStatus> {
        let exited = match self.exited() {
            Ok(exited) => exited,
            Err(error) => {
                // A foreign reaper/SIGCHLD policy can destroy the reservation. Never signal a
                // potentially reused group when ownership is no longer established.
                if error.raw_os_error() == Some(libc::ECHILD) {
                    self.armed = false;
                }
                return Err(error);
            }
        };
        // SAFETY: process_group(0) created this group; the unreaped leader reserves its id.
        let _ = unsafe { libc::killpg(self.pid(), libc::SIGKILL) };
        if !exited {
            // Also end a direct child that changed its own group. This PID is still reserved.
            self.child.kill()?;
        }
        // Keep the leader waitable throughout descendant cleanup, including a fork racing
        // the kernel's first group traversal. Waiting here does not reap or release its id.
        while !self.exited()? {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        let group_result = self.end_group();
        // No group or direct-child signal may follow a reap attempt, including in Drop.
        self.armed = false;
        let status = self.child.wait()?;
        group_result?;
        Ok(status)
    }

    fn end_group(&self) -> io::Result<()> {
        loop {
            // SAFETY: the exited, unreaped leader still reserves this group identifier.
            let signal = unsafe { libc::killpg(self.pid(), libc::SIGKILL) };
            let error = (signal != 0).then(io::Error::last_os_error);
            if error.as_ref().and_then(io::Error::raw_os_error) == Some(libc::ESRCH) {
                return Ok(());
            }
            let quiescent = super::platform::quiescent(self.pid())?;
            if let Some(error) = error {
                // XNU can return EPERM for a group containing only exited tasks. Never
                // suppress denial for a live descendant or an unverifiable inventory.
                if quiescent && error.raw_os_error() == Some(libc::EPERM) {
                    return Ok(());
                }
                return Err(error);
            }
            if quiescent {
                return Ok(());
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }

    pub fn fail(&mut self, cause: SupervisedError) -> SupervisedError {
        if !self.armed {
            return cause;
        }
        match self.finish() {
            Ok(_) => cause,
            Err(source) => SupervisedError::CleanupFailed {
                cause: Some(Box::new(cause)),
                source,
            },
        }
    }
}

impl Drop for Owner {
    fn drop(&mut self) {
        if self.armed {
            // Best effort during unwinding; ordinary paths return cleanup failures explicitly.
            let _ = self.finish();
        }
    }
}
