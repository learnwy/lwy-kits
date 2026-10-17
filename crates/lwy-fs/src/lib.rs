//! File-system mechanics with no product knowledge: the caller passes every path and value.
//!
//! - `atomic`      -- tmp-then-rename writes (whole or streamed), optionally with private
//!   permission bits
//! - `document`    -- split a `---` frontmatter document into frontmatter and a byte-preserved body
//! - `frontmatter` -- normalize and edit frontmatter through `serde_yaml::Value`, keeping unknown
//!   keys
//! - `edit`        -- read, parse, edit, and atomically write back a user-owned document; malformed
//!   input is an error and is never overwritten
//! - `lock`        -- cross-process advisory locks (exclusive or shared; wait never, forever, or up
//!   to a timeout) that the kernel releases when the holder dies

#![deny(missing_docs)]

mod atomic;
mod document;
mod edit;
mod frontmatter;
pub mod lock;

pub use atomic::{atomic_write, atomic_write_str, atomic_write_with};
pub use document::{SplitDoc, SplitError, join_document, split_document};
pub use edit::{EditError, EditOptions, Existing, edit_document};
pub use frontmatter::{
    EmitError, append_to_sequence, emit_value, ensure_key, normalize_document, parse_frontmatter,
    set_nested_scalar, set_scalar,
};
