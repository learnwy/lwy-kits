//! The i18n domain core: placeholder and plural grammar, catalog parsing and validation, the
//! keyed table and titles derived from it, and the `i18n.toml` manifest schema. Grouped to keep
//! the crate root within the folder-size cap; re-exported at the crate root so the public
//! `lwy_i18n::text` / `::catalog` / `::manifest` / … module paths are unchanged.

pub mod catalog;
pub mod manifest;
pub mod plural;
pub mod plural_suffix;
pub mod table;
pub mod text;
pub mod titles;
