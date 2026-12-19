//! lwy-i18n — the one i18n generator for every lwy repository. A repository keeps its catalogs
//! (`<name>.strings.json` beside the module they serve, or a repository catalog such as lwy's
//! `design/strings.json`) and an `i18n.toml` manifest; this crate validates them and renders every
//! file the clients compile: TypeScript dictionaries and keyed modules for the browser,
//! `Localizable.xcstrings`, `InfoPlist.xcstrings`, and Swift accessors for the Apple apps, and
//! the Swift key enum of a kit's key contract. It
//! owns the mechanism only, never a product's wording. `lwy-i18n generate|check` runs it.
//!
//! lib.rs is a facade; logic lives in modules, grouped into `core` (the domain model) and
//! `render` (the output renderers) to keep the crate root within the folder-size cap. Both groups
//! re-export their members here, so the public `lwy_i18n::<module>` paths are unchanged:
//! - `core::text`          — placeholder grammar, key format, CJK ranges, identifier casing
//! - `core::plural`        — `{count, plural, one {...} other {...}}` blocks
//! - `core::plural_suffix` — the check rejecting `(s)`/`(es)` in source texts, and its baseline
//! - `core::catalog`       — catalog parsing and validation (v1 and v2)
//! - `core::manifest`      — `i18n.toml`
//! - `core::table`         — keyed rows with one owner per key
//! - `core::titles`        — titles read from keyed TOML files
//! - `render::render_ts`        — web dictionaries (`<name>.strings.ts`)
//! - `render::render_single`    — keyed single modules (lwy's `shell-strings.ts`)
//! - `render::render_xcstrings` — Apple string catalogs in Xcode's formatting
//! - `render::render_swift`     — Swift key enum and typed accessors
//! - `glob`             — manifest path globs
//! - `project`          — loading a manifest and planning every output
//! - `audit`            — CJK, hand-written tables, and undeclared fixtures outside catalogs
//! - `check`            — committed equals fresh, the audit, and unused keys
//! - `files`            — the repository's file list and writing outputs

#![deny(missing_docs)]

pub mod audit;
pub mod check;
pub mod core;
pub mod files;
pub mod glob;
pub mod project;
pub mod render;

// Preserve the public module paths lwy_i18n::<module> after the core/ and render/ grouping.
pub use core::{catalog, manifest, plural, plural_suffix, table, text, titles};
pub use render::{render_single, render_swift, render_ts, render_xcstrings};

pub use audit::Finding;
pub use check::check;
pub use core::catalog::{Catalog, CatalogError, CatalogErrors, Entry, ParamKind};
pub use core::manifest::Manifest;
pub use project::{MANIFEST, Output, Plan, Project};
