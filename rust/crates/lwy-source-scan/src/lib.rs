//! Source-scan gates shared by every lwy repository, with no product knowledge.
//!
//! A repository's gate test (`tests/<rule>.rs`) walks its own trees with [`source_files`], keeps
//! its own allowlist of paths with [`covered`], and reports [`lines_where`] hits; the shapes live
//! here, so every repository rejects the same thing for the same reason.
//!
//! - `walk`        -- [`SourceFile`] and [`source_files`], which fails on a tree with no Rust file
//!   so a gate never passes by examining nothing
//! - `lines`       -- comment-aware line matching, allowlist prefixes, test-code boundaries, and
//!   the `// lwy:<escape> <reason>` markers ([`has_marker`])
//! - `pinned_size` -- a test pinning a collection's size to a large literal
//! - `kit_shapes`  -- hand-rolled kit work: civil-date math, temp-then-rename, URL-stringified
//!   request errors, constant-time comparisons, direct HTTP-client construction, and
//!   hardcoded `.runtime` paths
//! - `fail_open`   -- a config or state parse whose error becomes an empty value
//! - `blocking`    -- a blocking call inside an async body outside the blocking helper
//!
//! Comment lines are never hits. Shapes a test may legitimately spell are checked only in
//! [`production_text`] of non-[`is_test_path`] files.

#![deny(missing_docs)]

mod blocking;
mod fail_open;
mod kit_shapes;
mod lines;
mod pinned_size;
mod walk;

pub use blocking::{BLOCKING_OK, BlockingScan, blocking_in_async};
pub use fail_open::{FAIL_OPEN, fail_open_parse};
pub use kit_shapes::{
    direct_lwy_http_client, hand_rolled_constant_time_eq, hand_rolled_date,
    joins_root_runtime_literal, renames_a_temp, stringified_url_error, uses_outbound_client,
};
pub use lines::{
    covered, has_marker, is_comment, is_test_path, lines_where, lines_where_from, production_text,
    test_start,
};
pub use pinned_size::{COUNT_IS_BEHAVIOR, PINNED_SIZE_FLOOR, pinned_collection_size};
pub use walk::{SourceFile, source_files};
