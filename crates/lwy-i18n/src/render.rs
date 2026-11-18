//! The four output renderers, grouped to keep the crate root within the folder-size cap.
//! Re-exported at the crate root so the public `lwy_i18n::render_*` module paths are unchanged.

pub mod render_single;
pub mod render_swift;
pub mod render_ts;
pub mod render_xcstrings;
