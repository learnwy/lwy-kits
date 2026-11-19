//! Concrete private storage declarations retain typed children and exact widths.

/// Already resolved genuine public storage imports. No package discovery or
/// invented helper declaration occurs at this syntax boundary.
pub(in crate::semantic::render::typescript) struct StorageNames<'a> {
    pub root: &'a str,
    pub owned: &'a str,
    pub token: &'a str,
    pub presence: &'a str,
    pub scalars: super::super::super::scalar_image::ScalarPorts<'a>,
}
