//! Cross-process advisory locks: the one owner of how an lwy program takes a file lock.
//!
//! A [`FileLock`] holds a kernel advisory lock (`flock` on Unix, `LockFileEx` on Windows, through
//! `std::fs::File`) on an open file or directory for as long as the value lives. The kernel drops
//! the lock when the handle closes, which includes the holder exiting or crashing, so a lock can
//! never go stale and nothing has to guess whether a holder is alive. The lock file's existence
//! means nothing; it is never deleted on release (deleting it would let a second process lock a
//! fresh file at the same path while a third still holds the unlinked one).
//!
//! Locks are advisory: they exclude only the processes that take them. Two handles opened
//! separately exclude each other even inside one process, so a lock is never reentrant.
//!
//! The shared Clippy configuration (lwy-standards) disallows `File::lock`, `File::try_lock`, their
//! shared forms, and `libc::flock` everywhere else, so every lock goes through this module.

use std::fs::{File, OpenOptions, TryLockError};
use std::path::Path;
use std::time::Duration;

/// How often a [`Wait::Timeout`] retries a contended lock.
const RETRY_INTERVAL: Duration = Duration::from_millis(10);

/// Who else may hold the lock at the same time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// No other holder: a writer.
    Exclusive,
    /// Other shared holders, but no exclusive one: a reader.
    Shared,
}

/// What to do when another holder has the lock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wait {
    /// Return [`LockError::Contended`] at once.
    Never,
    /// Block until the lock is free.
    Forever,
    /// Retry until the lock is free or about this long has passed, then return
    /// [`LockError::Contended`].
    Timeout(Duration),
}

/// Why a lock was not taken.
#[derive(Debug, thiserror::Error)]
pub enum LockError {
    /// Another holder has the lock and the [`Wait`] policy gave up.
    #[error("the lock is held by another holder")]
    Contended,
    /// The file could not be opened or locked.
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

impl From<LockError> for std::io::Error {
    fn from(error: LockError) -> Self {
        match error {
            LockError::Contended => {
                std::io::Error::new(std::io::ErrorKind::WouldBlock, LockError::Contended)
            }
            LockError::Io(error) => error,
        }
    }
}

/// A held advisory lock on an open file; released when dropped (or when the process ends,
/// however it ends).
#[derive(Debug)]
pub struct FileLock {
    file: File,
}

impl FileLock {
    /// Lock the file at `path`, creating it (empty, never truncated) when it is missing. The
    /// parent directory must exist.
    pub fn open(path: &Path, mode: Mode, wait: Wait) -> Result<Self, LockError> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)?;
        Self::acquire(file, mode, wait)
    }

    /// Lock a file the caller opened (a lock file with its own open rules, or the data file
    /// itself). The returned lock owns the file.
    pub fn acquire(file: File, mode: Mode, wait: Wait) -> Result<Self, LockError> {
        match wait {
            Wait::Forever => block(&file, mode)?,
            Wait::Never => try_once(&file, mode)?,
            Wait::Timeout(limit) => retry(&file, mode, limit)?,
        }
        Ok(Self { file })
    }

    /// Lock the directory `dir` itself, creating nothing. Use it to serialize updates of the
    /// documents in a directory whose contents are committed, where a lock file would be a new
    /// path. The lock survives files in it being replaced by rename. Unix only; elsewhere it is
    /// `ErrorKind::Unsupported`.
    pub fn directory(dir: &Path, mode: Mode, wait: Wait) -> Result<Self, LockError> {
        Self::acquire(open_directory(dir)?, mode, wait)
    }

    /// The locked file.
    pub fn file(&self) -> &File {
        &self.file
    }

    /// The locked file, for reading or writing through the lock's handle.
    pub fn file_mut(&mut self) -> &mut File {
        &mut self.file
    }
}

#[expect(
    clippy::disallowed_methods,
    reason = "lwy_fs::lock is the one owner of advisory file locks"
)]
fn block(file: &File, mode: Mode) -> std::io::Result<()> {
    match mode {
        Mode::Exclusive => file.lock(),
        Mode::Shared => file.lock_shared(),
    }
}

#[expect(
    clippy::disallowed_methods,
    reason = "lwy_fs::lock is the one owner of advisory file locks"
)]
fn try_once(file: &File, mode: Mode) -> Result<(), LockError> {
    let attempt = match mode {
        Mode::Exclusive => file.try_lock(),
        Mode::Shared => file.try_lock_shared(),
    };
    match attempt {
        Ok(()) => Ok(()),
        Err(TryLockError::WouldBlock) => Err(LockError::Contended),
        Err(TryLockError::Error(error)) => Err(LockError::Io(error)),
    }
}

/// Retry every [`RETRY_INTERVAL`] until `limit` has been slept. The time is counted in sleeps
/// rather than read from a clock, so this crate never reads ambient time.
fn retry(file: &File, mode: Mode, limit: Duration) -> Result<(), LockError> {
    let mut slept = Duration::ZERO;
    loop {
        match try_once(file, mode) {
            Err(LockError::Contended) if slept < limit => {
                let pause = RETRY_INTERVAL.min(limit - slept);
                std::thread::sleep(pause);
                slept += pause;
            }
            outcome => return outcome,
        }
    }
}

#[cfg(unix)]
fn open_directory(dir: &Path) -> std::io::Result<File> {
    let file = File::open(dir)?;
    if !file.metadata()?.is_dir() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotADirectory,
            "a directory lock needs a directory",
        ));
    }
    Ok(file)
}

#[cfg(not(unix))]
fn open_directory(_dir: &Path) -> std::io::Result<File> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "directory locks need Unix",
    ))
}
