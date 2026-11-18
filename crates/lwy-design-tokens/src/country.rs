//! Country reference data and its renderers, grouped to keep the crate root
//! within the folder-size cap. Re-exported at the crate root so the public
//! `lwy_design_tokens::countries` / `::country_render` module paths are unchanged.

pub mod countries;
pub mod country_render;
