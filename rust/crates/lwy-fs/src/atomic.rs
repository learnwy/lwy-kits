//! Atomic file writes: one tmp-then-rename implementation instead of a copy per caller.
//!
//! Convention:
//! - Create a fresh temp file `<file>.<random>.lwytmp` in the target's directory (exclusive
//!   create, so two concurrent writers of one path never share a temp file), optionally restricted
//!   to `mode` (such as `0o600`) before its first byte, then `sync_all()` (flush to disk), then
//!   atomically `rename` it over the target. Concurrent writers each rename a complete file: the
//!   last rename wins and the target is always one whole version.
//! - `mode: Some(0o600)` is for secret files (key/token); `None` inherits the process umask
//!   (as a plain `File::create` would).
//!
//! Each caller keeps its own error type and just wraps this with `.map_err(...)`.

use std::ffi::OsString;
use std::fs::File;
use std::io::Write;
use std::path::Path;

/// The suffix every temp file carries, so an ignore rule or a cleanup can match `*.lwytmp`.
const TMP_SUFFIX: &str = ".lwytmp";

/// Atomically write bytes. If `mode` is Some(unix permission bits) (such as `0o600`), the temp
/// file has it before anything is written, so the target is restricted the moment it appears.
///
/// Failure cleanup: on an error at any step, the temp file is removed, so no half-written file is
/// left behind.
pub fn atomic_write(path: &Path, bytes: &[u8], mode: Option<u32>) -> std::io::Result<()> {
    atomic_write_with(path, mode, |file| file.write_all(bytes))
}

/// Atomically write a string (convenience wrapper).
pub fn atomic_write_str(path: &Path, content: &str, mode: Option<u32>) -> std::io::Result<()> {
    atomic_write(path, content.as_bytes(), mode)
}

/// Atomically write a streamed body: `write` fills the temp file (already restricted to `mode`),
/// which is then synced and renamed over `path`. An error from `write` or any step leaves the
/// target as it was and removes the temp file.
pub fn atomic_write_with<E>(
    path: &Path,
    mode: Option<u32>,
    write: impl FnOnce(&mut File) -> Result<(), E>,
) -> Result<(), E>
where
    E: From<std::io::Error>,
{
    let dir = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    std::fs::create_dir_all(dir)?;
    // The temp file sits in the same directory as the target (so the rename is atomic and does not
    // fail across disks). Dropping it before `persist` removes it, which is the failure cleanup.
    let prefix = temp_prefix(path);
    let mut tmp = temp_builder(&prefix, mode).tempfile_in(dir)?;
    // Exact bits for a restricted mode (the create above is subject to the umask, which can only
    // narrow it): the content is never readable by others, in the temp file or the target.
    #[cfg(unix)]
    if let Some(m) = mode {
        use std::os::unix::fs::PermissionsExt;
        tmp.as_file()
            .set_permissions(std::fs::Permissions::from_mode(m))?;
    }
    write(tmp.as_file_mut())?;
    tmp.as_file().sync_all()?;
    tmp.persist(path).map_err(|e| E::from(e.error))?;
    Ok(())
}

/// The temp-name prefix `<file>.`; the builder adds random characters and [`TMP_SUFFIX`].
fn temp_prefix(path: &Path) -> OsString {
    let mut prefix = path
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_default();
    prefix.push(".");
    prefix
}

/// A builder for `<file>.<random>.lwytmp`, created with `mode` (or the umask default) from the
/// start.
fn temp_builder(prefix: &OsString, mode: Option<u32>) -> tempfile::Builder<'_, 'static> {
    let mut builder = tempfile::Builder::new();
    builder.prefix(prefix).suffix(TMP_SUFFIX);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // `tempfile` defaults to 0600; an unrestricted write keeps the ordinary umask default.
        builder.permissions(std::fs::Permissions::from_mode(mode.unwrap_or(0o666)));
    }
    #[cfg(not(unix))]
    let _ = mode; // Permission bits are ignored on non-unix.
    builder
}

#[cfg(test)]
mod tests;
