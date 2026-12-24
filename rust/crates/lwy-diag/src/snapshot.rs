//! A bounded byte snapshot of an event stream, coordinated with [`crate::NdjsonSink`] writers.
//!
//! The reader takes the stream's stable sibling lock (shared), verifies that the opened file is
//! the same physical regular file as the path before, under, and after the read, and refuses a
//! stream larger than the caller's budget. It never modifies the stream. Interpreting the bytes
//! (which records count, how they aggregate) is the host's query.

use crate::sink::{hold, hold_coordination_lock};
use lwy_fs::lock::Mode;
use std::fs::{File, Metadata, OpenOptions};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use thiserror::Error;

/// Why a snapshot could not be taken.
#[derive(Debug, Error)]
pub enum SnapshotError {
    /// File access or coordination failed.
    #[error("{0}")]
    Io(#[from] io::Error),
    /// The stream directory or file is a symlink or not a regular path.
    #[error("not a regular path: {0}")]
    UnsafePath(PathBuf),
    /// The stream exceeds the caller's byte budget.
    #[error(
        "stream exceeds the {max_bytes} byte read limit (observed at least {observed_bytes} bytes)"
    )]
    TooLarge {
        /// Bytes observed so far (a lower bound).
        observed_bytes: u64,
        /// The caller's budget.
        max_bytes: u64,
    },
    /// The stream's length changed while it was read under the shared lock (a writer that does
    /// not take the coordination lock).
    #[error("stream changed during the shared-lock read")]
    Changed,
}

/// Read the whole stream at `path` under the writer's shared lock, refusing more than
/// `max_bytes`. A missing directory or file is `Ok(None)`.
pub fn read_locked_snapshot(path: &Path, max_bytes: u64) -> Result<Option<Vec<u8>>, SnapshotError> {
    let directory = path.parent().unwrap_or(Path::new("."));
    match std::fs::symlink_metadata(directory) {
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => {
            return Err(SnapshotError::UnsafePath(directory.to_path_buf()));
        }
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    }

    let _coordination = hold_coordination_lock(path, Mode::Shared)?;

    let path_before_open = match std::fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => {
            return Err(SnapshotError::UnsafePath(path.to_path_buf()));
        }
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    let opened = OpenOptions::new().read(true).open(path)?;
    ensure_open_file_matches(path, &path_before_open, &opened)?;

    // Stay compatible with old writers that lock only the data inode; the authoritative
    // coordination point is the sibling lock above.
    let mut held = hold(opened, Mode::Shared)?;
    let file = held.file_mut();
    let path_under_lock = std::fs::symlink_metadata(path)?;
    ensure_open_file_matches(path, &path_under_lock, file)?;
    let declared_bytes = file.metadata()?.len();
    if declared_bytes > max_bytes {
        return Err(SnapshotError::TooLarge {
            observed_bytes: declared_bytes,
            max_bytes,
        });
    }

    let mut bytes = Vec::with_capacity(declared_bytes as usize);
    {
        let mut limited = file.take(max_bytes + 1);
        limited.read_to_end(&mut bytes)?;
    }
    if bytes.len() as u64 > max_bytes {
        return Err(SnapshotError::TooLarge {
            observed_bytes: bytes.len() as u64,
            max_bytes,
        });
    }

    let path_after_read = std::fs::symlink_metadata(path)?;
    ensure_open_file_matches(path, &path_after_read, held.file())?;
    if held.file().metadata()?.len() != bytes.len() as u64 {
        return Err(SnapshotError::Changed);
    }
    Ok(Some(bytes))
}

fn ensure_open_file_matches(
    path: &Path,
    path_metadata: &Metadata,
    file: &File,
) -> Result<(), SnapshotError> {
    if path_metadata.file_type().is_symlink() || !path_metadata.is_file() {
        return Err(SnapshotError::UnsafePath(path.to_path_buf()));
    }
    let open_metadata = file.metadata()?;
    if !open_metadata.is_file() || !same_physical_file(path_metadata, &open_metadata) {
        return Err(SnapshotError::UnsafePath(path.to_path_buf()));
    }
    Ok(())
}

#[cfg(unix)]
fn same_physical_file(left: &Metadata, right: &Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    left.dev() == right.dev() && left.ino() == right.ino()
}

#[cfg(not(unix))]
fn same_physical_file(_left: &Metadata, _right: &Metadata) -> bool {
    true
}

#[cfg(test)]
#[expect(
    clippy::disallowed_methods,
    reason = "the kit's own tests construct the sink it defines; products open it through their owned stream"
)]
mod tests;
