//! Atomic file writes: one tmp-then-rename implementation instead of a copy per caller.
//!
//! Convention:
//! - Write a temp file `<path>.lwytmp`, optionally restricted to `mode` (such as `0o600`) before
//!   its first byte, then `sync_all()` (flush to disk), then atomically `rename` to the target.
//! - `mode: Some(0o600)` is for secret files (key/token); `None` inherits the default.
//!
//! Each caller keeps its own error type and just wraps this with `.map_err(...)`. Pure std.

use std::fs::File;
use std::io::Write;
use std::path::Path;

/// Atomically write bytes. If `mode` is Some(unix permission bits) (such as `0o600`), the temp
/// file has it before anything is written, so the target is restricted the moment it appears.
///
/// Failure cleanup: on an error at any step, the temp file is removed on a best-effort basis, so
/// no half-written file is left behind.
pub fn atomic_write(path: &Path, bytes: &[u8], mode: Option<u32>) -> std::io::Result<()> {
    atomic_write_with(path, mode, |file| file.write_all(bytes))
}

/// Atomically write a string (convenience wrapper).
pub fn atomic_write_str(path: &Path, content: &str, mode: Option<u32>) -> std::io::Result<()> {
    atomic_write(path, content.as_bytes(), mode)
}

/// Atomically write a streamed body: `write` fills the temp file (already restricted to `mode`),
/// which is then synced and renamed over `path`. An error from `write` or any step leaves the
/// target as it was and removes the temp file on a best-effort basis.
pub fn atomic_write_with<E>(
    path: &Path,
    mode: Option<u32>,
    write: impl FnOnce(&mut File) -> Result<(), E>,
) -> Result<(), E>
where
    E: From<std::io::Error>,
{
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    // The temp file sits in the same directory as the target (so the rename is atomic and does not
    // fail across disks).
    let tmp = tmp_sibling(path);
    let res = write_tmp_then_rename(&tmp, path, mode, write);
    if res.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    res
}

fn write_tmp_then_rename<E>(
    tmp: &Path,
    path: &Path,
    mode: Option<u32>,
    write: impl FnOnce(&mut File) -> Result<(), E>,
) -> Result<(), E>
where
    E: From<std::io::Error>,
{
    {
        let mut f = File::create(tmp)?;
        // Permissions such as 0600 are set before the first byte (a stale temp file may have
        // been wider): the content is never readable by others, in the temp file or the target.
        #[cfg(unix)]
        if let Some(m) = mode {
            use std::os::unix::fs::PermissionsExt;
            f.set_permissions(std::fs::Permissions::from_mode(m))?;
        }
        #[cfg(not(unix))]
        let _ = mode; // Permission bits are ignored on non-unix.
        write(&mut f)?;
        f.sync_all()?;
    }
    std::fs::rename(tmp, path).map_err(E::from)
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

    #[test]
    #[cfg(unix)]
    fn streamed_write_is_restricted_before_the_first_byte() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("sealed");
        // A stale, world-readable temp file from an earlier crash must be tightened too.
        std::fs::write(dir.path().join("sealed.lwytmp"), "stale").unwrap();
        std::fs::set_permissions(
            dir.path().join("sealed.lwytmp"),
            std::fs::Permissions::from_mode(0o644),
        )
        .unwrap();
        atomic_write_with(&p, Some(0o600), |file| {
            let mode = file.metadata()?.permissions().mode();
            assert_eq!(mode & 0o777, 0o600, "restricted while writing");
            file.write_all(b"cipher")
        })
        .unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"cipher");
        let mode = std::fs::metadata(&p).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    #[test]
    fn failed_streamed_write_keeps_the_target_and_removes_the_temp() {
        #[derive(Debug)]
        struct Sealing;
        impl From<std::io::Error> for Sealing {
            fn from(_: std::io::Error) -> Self {
                Sealing
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("f");
        atomic_write_str(&p, "old", None).unwrap();
        let result = atomic_write_with(&p, None, |file| {
            file.write_all(b"partial")?;
            Err(Sealing)
        });
        assert!(result.is_err());
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "old");
        assert!(!dir.path().join("f.lwytmp").exists());
    }
}
