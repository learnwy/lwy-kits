//! Rejected fixture: a cross-process lock is taken through `lwy_fs::lock` (one owner, released
//! when the holder dies, a timeout), never by calling `File::lock` or `File::try_lock` directly.

use std::fs::File;
use std::path::Path;

/// Takes the lock the forbidden way: a second, unowned lock implementation.
pub fn hold(path: &Path) -> std::io::Result<File> {
    let file = File::create(path)?;
    file.lock()?;
    Ok(file)
}

/// Probes the lock the forbidden way.
pub fn probe(path: &Path) -> bool {
    File::open(path).is_ok_and(|file| file.try_lock().is_ok())
}
