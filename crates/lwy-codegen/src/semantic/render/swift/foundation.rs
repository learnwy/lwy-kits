//! Leaf Swift emission helpers shared by every layer: the UTF-8 text buffer,
//! symbol naming, source marks, rejection mapping, the package manifest and
//! scalar rendering. Grouped to keep the swift folder within the source-file
//! cap; visibility stays bounded to the swift render module.
pub(super) mod names;
pub(super) mod package;
pub(super) mod rejection;
pub(super) mod scalar;
pub(super) mod source_marks;
pub(super) mod text;
