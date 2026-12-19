//! The stream's file mechanics: the sibling coordination lock, owner-only data and temporary
//! files, and the checks that an open handle is still the regular file at its path.

use lwy_fs::lock::{FileLock, Mode, Wait};
use std::ffi::OsString;
use std::fs::{File, Metadata, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};

const LOCK_SUFFIX: &str = ".lock";

pub(crate) fn event_lock_path(data_path: &Path) -> io::Result<PathBuf> {
    sibling_path(data_path, LOCK_SUFFIX)
}

/// Open the stream's stable sibling lock file and hold it in `mode` (blocking), checking that the
/// locked handle is still the regular file at the lock path.
pub(crate) fn hold_coordination_lock(data_path: &Path, mode: Mode) -> io::Result<FileLock> {
    let lock_path = event_lock_path(data_path)?;
    reject_symlink_or_non_regular(&lock_path, false)?;
    let mut options = OpenOptions::new();
    options.create(true).read(true).write(true);
    apply_create_mode(&mut options);
    let file = options.open(&lock_path)?;
    ensure_open_regular_matches_path(&file, &lock_path)?;
    set_private_mode(&file)?;
    let lock = hold(file, mode)?;
    ensure_open_regular_matches_path(lock.file(), &lock_path)?;
    Ok(lock)
}

/// Hold an advisory lock on an open file until the returned lock is dropped (blocking).
pub(crate) fn hold(file: File, mode: Mode) -> io::Result<FileLock> {
    Ok(FileLock::acquire(file, mode, Wait::Forever)?)
}

pub(super) fn open_data_file(path: &Path) -> io::Result<File> {
    reject_symlink_or_non_regular(path, false)?;
    let mut options = OpenOptions::new();
    options.create(true).read(true).write(true);
    apply_create_mode(&mut options);
    let file = options.open(path)?;
    ensure_open_regular_matches_path(&file, path)?;
    set_private_mode(&file)?;
    Ok(file)
}

pub(super) fn open_existing_data_file(path: &Path) -> io::Result<Option<File>> {
    match std::fs::symlink_metadata(path) {
        Ok(_) => reject_symlink_or_non_regular(path, false)?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    }
    let file = OpenOptions::new().read(true).open(path)?;
    ensure_open_regular_matches_path(&file, path)?;
    Ok(Some(file))
}

pub(super) fn open_reusable_temp_file(path: &Path) -> io::Result<File> {
    reject_symlink_or_non_regular(path, false)?;
    let mut options = OpenOptions::new();
    options.create(true).read(true).write(true);
    apply_create_mode(&mut options);
    let file = options.open(path)?;
    ensure_open_regular_matches_path(&file, path)?;
    set_private_mode(&file)?;
    file.set_len(0)?;
    Ok(file)
}

pub(super) fn sibling_path(path: &Path, suffix: &str) -> io::Result<PathBuf> {
    let file_name = path.file_name().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("event path has no file name: {}", path.display()),
        )
    })?;
    let mut sibling_name = OsString::from(file_name);
    sibling_name.push(suffix);
    Ok(path.with_file_name(sibling_name))
}

pub(super) fn reject_symlink_or_non_regular(path: &Path, allow_directory: bool) -> io::Result<()> {
    let metadata = match std::fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    if metadata.file_type().is_symlink()
        || !(metadata.is_file() || (allow_directory && metadata.is_dir()))
    {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!(
                "event path is not a permitted regular path: {}",
                path.display()
            ),
        ));
    }
    Ok(())
}

pub(crate) fn ensure_open_regular_matches_path(file: &File, path: &Path) -> io::Result<()> {
    let path_metadata = std::fs::symlink_metadata(path)?;
    let open_metadata = file.metadata()?;
    if path_metadata.file_type().is_symlink()
        || !path_metadata.is_file()
        || !open_metadata.is_file()
        || !same_physical_file(&path_metadata, &open_metadata)
    {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!(
                "event path changed or is not a regular file: {}",
                path.display()
            ),
        ));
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

#[cfg(unix)]
fn apply_create_mode(options: &mut OpenOptions) {
    use std::os::unix::fs::OpenOptionsExt;
    options.mode(0o600);
}

#[cfg(not(unix))]
fn apply_create_mode(_options: &mut OpenOptions) {}

#[cfg(unix)]
fn set_private_mode(file: &File) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    file.set_permissions(std::fs::Permissions::from_mode(0o600))
}

#[cfg(not(unix))]
fn set_private_mode(_file: &File) -> io::Result<()> {
    Ok(())
}

#[cfg(unix)]
pub(super) fn sync_directory(directory: &Path) -> io::Result<()> {
    File::open(directory)?.sync_all()
}

#[cfg(not(unix))]
pub(super) fn sync_directory(_directory: &Path) -> io::Result<()> {
    Ok(())
}
