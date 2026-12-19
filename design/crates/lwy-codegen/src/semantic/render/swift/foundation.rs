//! Leaf Swift emission helpers shared by every layer: the UTF-8 text buffer,
//! symbol naming, source marks, rejection mapping, the package manifest and
//! scalar rendering. Grouped to keep the swift folder within the source-file
//! cap; visibility stays bounded to the swift render module.
pub(in crate::semantic::render::swift) mod names;
pub(in crate::semantic::render::swift) mod package;
pub(in crate::semantic::render::swift) mod rejection;
pub(in crate::semantic::render::swift) mod scalar;
pub(in crate::semantic::render::swift) mod source_marks;
pub(in crate::semantic::render::swift) mod text;
