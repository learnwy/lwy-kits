//! lwy-i18n — the one i18n generator for every lwy repository. A repository keeps its catalogs
//! (`<name>.strings.json` beside the module they serve, or a repository catalog such as lwy's
//! `design/strings.json`) and an `i18n.toml` manifest; this crate validates them and renders every
//! file the clients compile: TypeScript dictionaries and keyed modules for the browser,
//! `Localizable.xcstrings`, `InfoPlist.xcstrings`, and Swift accessors for the Apple apps, and
//! the Swift key enum of a kit's key contract. It
//! owns the mechanism only, never a product's wording. `lwy-i18n generate|check` runs it.
//!
//! lib.rs is a facade; logic lives in modules:
//! - `text`             — placeholder grammar, key format, CJK ranges, identifier casing
//! - `plural`           — `{count, plural, one {...} other {...}}` blocks
//! - `plural_suffix`    — the check rejecting `(s)`/`(es)` in source texts, and its baseline
//! - `catalog`          — catalog parsing and validation (v1 and v2)
//! - `manifest`         — `i18n.toml`
//! - `glob`             — manifest path globs
//! - `table`            — keyed rows with one owner per key
//! - `titles`           — titles read from keyed TOML files
//! - `render_ts`        — web dictionaries (`<name>.strings.ts`)
//! - `render_single`    — keyed single modules (lwy's `shell-strings.ts`)
//! - `render_xcstrings` — Apple string catalogs in Xcode's formatting
//! - `render_swift`     — Swift key enum and typed accessors
//! - `project`          — loading a manifest and planning every output
//! - `audit`            — CJK, hand-written tables, and undeclared fixtures outside catalogs
//! - `check`            — committed equals fresh, the audit, and unused keys
//! - `files`            — the repository's file list and writing outputs

#![deny(missing_docs)]

pub mod audit;
pub mod catalog;
pub mod check;
pub mod files;
pub mod glob;
pub mod manifest;
pub mod plural;
pub mod plural_suffix;
pub mod project;
pub mod render_single;
pub mod render_swift;
pub mod render_ts;
pub mod render_xcstrings;
pub mod table;
pub mod text;
pub mod titles;

pub use audit::Finding;
pub use catalog::{Catalog, CatalogError, CatalogErrors, Entry, ParamKind};
pub use check::check;
pub use manifest::Manifest;
pub use project::{MANIFEST, Output, Plan, Project};
