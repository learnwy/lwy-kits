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
mod tests {
    use super::*;

    fn temp_files(dir: &Path) -> Vec<String> {
        std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|name| name.ends_with(TMP_SUFFIX))
            .collect()
    }

    #[test]
    fn writes_and_reads_back() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("a/b/c.txt");
        atomic_write_str(&p, "hello", None).unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "hello");
        assert!(
            temp_files(&dir.path().join("a/b")).is_empty(),
            "no temp left behind"
        );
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
    fn no_mode_keeps_the_umask_default_not_private() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let control = dir.path().join("control");
        std::fs::write(&control, "x").unwrap();
        let p = dir.path().join("public");
        atomic_write_str(&p, "x", None).unwrap();
        let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&p), mode(&control), "same bits as a plain create");
    }

    #[test]
    #[cfg(unix)]
    fn streamed_write_is_restricted_before_the_first_byte() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("sealed");
        // A stale temp file under the former fixed name is neither reused nor widened into.
        let stale = dir.path().join("sealed.lwytmp");
        std::fs::write(&stale, "stale").unwrap();
        atomic_write_with(&p, Some(0o600), |file| {
            let mode = file.metadata()?.permissions().mode();
            assert_eq!(mode & 0o777, 0o600, "restricted while writing");
            file.write_all(b"cipher")
        })
        .unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"cipher");
        let mode = std::fs::metadata(&p).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        assert_eq!(std::fs::read_to_string(&stale).unwrap(), "stale");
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
        assert!(temp_files(dir.path()).is_empty(), "the temp is removed");
    }

    #[test]
    fn failed_rename_removes_the_temp() {
        let dir = tempfile::tempdir().unwrap();
        // The target is a non-empty directory, so the rename fails after the body was written.
        let p = dir.path().join("occupied");
        std::fs::create_dir(&p).unwrap();
        std::fs::write(p.join("child"), "x").unwrap();
        assert!(atomic_write_str(&p, "body", None).is_err());
        assert!(temp_files(dir.path()).is_empty(), "the temp is removed");
    }
}
