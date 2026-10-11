//! Edit a user-owned document in place without ever losing it.
//!
//! The rule this module enforces: read the existing file, parse it into a value or document
//! container that keeps the keys the caller does not own, apply the caller's edit, and write the
//! result back atomically. A file that does not parse is an error and is left byte for byte as it
//! was; it is never treated as empty, because the next write would replace every key the caller
//! does not know with nothing. A missing file is reported to the parser as [`Existing::Missing`]
//! so the caller decides whether that is a new document or an error. An edit that reports no
//! change writes nothing.
//!
//! The caller brings the format (`toml_edit::DocumentMut`, `serde_json::Value`,
//! `serde_yaml::Value`, ...) through the `parse` and `render` closures, so this crate stays free
//! of format dependencies.

use crate::atomic::atomic_write_str;
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

/// What the file held before the edit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Existing<'a> {
    /// No file at the path.
    Missing,
    /// The file's text, as read (possibly empty or only whitespace).
    Text(&'a str),
}

/// Limits for the read and the permission bits of the written file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EditOptions {
    /// Refuse a file larger than this many bytes, before reading it.
    pub max_bytes: Option<u64>,
    /// Unix permission bits for the written file (set before the rename), such as `0o600`.
    pub mode: Option<u32>,
}

/// Why an edit did not complete. In every case the original file is unchanged.
#[derive(Debug)]
pub enum EditError<E> {
    /// The file exists but could not be read.
    Read {
        /// The document's path.
        path: PathBuf,
        /// The read error.
        source: io::Error,
    },
    /// The file is larger than [`EditOptions::max_bytes`].
    TooLarge {
        /// The document's path.
        path: PathBuf,
        /// Its size in bytes.
        len: u64,
        /// The limit.
        max: u64,
    },
    /// The caller's parser rejected the existing text (or the missing file).
    Parse {
        /// The document's path.
        path: PathBuf,
        /// The parser's error.
        source: E,
    },
    /// The caller's edit failed.
    Edit(E),
    /// The caller's renderer could not serialize the edited document.
    Render(E),
    /// The rendered document could not be written; the temporary file was removed.
    Write {
        /// The document's path.
        path: PathBuf,
        /// The write error.
        source: io::Error,
    },
}

impl<E: fmt::Display> fmt::Display for EditError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read { path, source } => write!(f, "read {}: {source}", path.display()),
            Self::TooLarge { path, len, max } => write!(
                f,
                "{} is {len} bytes, over the {max} byte limit",
                path.display()
            ),
            Self::Parse { path, source } => write!(f, "{}: {source}", path.display()),
            Self::Edit(source) | Self::Render(source) => write!(f, "{source}"),
            Self::Write { path, source } => write!(f, "write {}: {source}", path.display()),
        }
    }
}

impl<E: fmt::Debug + fmt::Display> std::error::Error for EditError<E> {}

/// Read `path`, parse it with `parse`, apply `edit`, and when `edit` reports a change write
/// `render`'s output back atomically. Returns whether the file was written.
///
/// The file is left untouched when it cannot be read, is too large, does not parse, when the
/// edit or the rendering fails, or when the edit reports no change.
pub fn edit_document<D, E>(
    path: &Path,
    options: EditOptions,
    parse: impl FnOnce(Existing<'_>) -> Result<D, E>,
    edit: impl FnOnce(&mut D) -> Result<bool, E>,
    render: impl FnOnce(&D) -> Result<String, E>,
) -> Result<bool, EditError<E>> {
    let text = read_existing(path, options.max_bytes)?;
    let existing = match &text {
        Some(text) => Existing::Text(text),
        None => Existing::Missing,
    };
    let mut document = parse(existing).map_err(|source| EditError::Parse {
        path: path.to_path_buf(),
        source,
    })?;
    if !edit(&mut document).map_err(EditError::Edit)? {
        return Ok(false);
    }
    let text = render(&document).map_err(EditError::Render)?;
    atomic_write_str(path, &text, options.mode).map_err(|source| EditError::Write {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(true)
}

fn read_existing<E>(path: &Path, max_bytes: Option<u64>) -> Result<Option<String>, EditError<E>> {
    let read_error = |source| EditError::Read {
        path: path.to_path_buf(),
        source,
    };
    match std::fs::metadata(path) {
        Ok(meta) => {
            if let Some(max) = max_bytes
                && meta.len() > max
            {
                return Err(EditError::TooLarge {
                    path: path.to_path_buf(),
                    len: meta.len(),
                    max,
                });
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(read_error(error)),
    }
    std::fs::read_to_string(path).map(Some).map_err(read_error)
}
