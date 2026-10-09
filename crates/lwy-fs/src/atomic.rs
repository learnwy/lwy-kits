//! Atomic file writes (infra), consolidating the 8+ duplicated tmp-then-rename implementations
//! across the repository.
//!
//! Unified convention (taking the strictest of the copies):
//! - Write a temp file `<path>.lwytmp`, then `sync_all()` (flush to disk), then optionally
//!   `chmod 0600` (set before the rename to avoid a window), then atomically `rename` to the
//!   target.
//! - `mode: Some(0o600)` is for secret files (key/token); `None` inherits the default.
//!
//! Each caller keeps its own error type and just wraps this with `.map_err(...)`. Pure std, no new
//! dependencies.

use std::io::Write;
use std::path::Path;

/// Atomically write bytes. If `mode` is Some(unix permission bits) (such as `0o600`), it is set on
/// the temp file before the rename.
///
/// Failure cleanup: on an error at any step, the temp file is removed on a best-effort basis, so
/// no half-written file is left behind.
pub fn atomic_write(path: &Path, bytes: &[u8], mode: Option<u32>) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    // The temp file sits in the same directory as the target (so the rename is atomic and does not
    // fail across disks).
    let tmp = tmp_sibling(path);
    let res = write_tmp_then_rename(&tmp, path, bytes, mode);
    if res.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    res
}

/// Atomically write a string (convenience wrapper).
pub fn atomic_write_str(path: &Path, content: &str, mode: Option<u32>) -> std::io::Result<()> {
    atomic_write(path, content.as_bytes(), mode)
}

fn write_tmp_then_rename(
    tmp: &Path,
    path: &Path,
    bytes: &[u8],
    mode: Option<u32>,
) -> std::io::Result<()> {
    {
        let mut f = std::fs::File::create(tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    // Permissions such as 0600 are set on the temp file before the rename: the target is already
    // restricted the moment it appears, with no "readable window".
    #[cfg(unix)]
    if let Some(m) = mode {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(tmp, std::fs::Permissions::from_mode(m))?;
    }
    #[cfg(not(unix))]
    let _ = mode; // Permission bits are ignored on non-unix.
    std::fs::rename(tmp, path)
}

/// Same-directory temp file name `<file>.lwytmp` (the same directory keeps the rename atomic).
fn tmp_sibling(path: &Path) -> std::path::PathBuf {
    let name = path
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_default();
    let mut tmp_name = name;
    tmp_name.push(".lwytmp");
    match path.parent() {
        Some(dir) => dir.join(tmp_name),
        None => std::path::PathBuf::from(tmp_name),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_and_reads_back() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("a/b/c.txt");
        atomic_write_str(&p, "hello", None).unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "hello");
        // no tmp left behind.
        assert!(!dir.path().join("a/b/c.txt.lwytmp").exists());
    }

    #[test]
    fn overwrites_atomically() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("f");
        atomic_write_str(&p, "one", None).unwrap();
        atomic_write_str(&p, "two", None).unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "two");
    }

    #[test]
    #[cfg(unix)]
    fn mode_0600_is_applied() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("secret");
        atomic_write_str(&p, "sk-xxx", Some(0o600)).unwrap();
        let mode = std::fs::metadata(&p).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    #[test]
    #[cfg(unix)]
    fn no_mode_leaves_default_readable() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("public");
        atomic_write_str(&p, "x", None).unwrap();
        let mode = std::fs::metadata(&p).unwrap().permissions().mode();
        // default create is 0644-ish (umask-dependent); at least owner-readable, not forced 0600.
        assert!(mode & 0o400 != 0);
    }
}
