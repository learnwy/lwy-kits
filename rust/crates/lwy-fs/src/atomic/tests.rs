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
