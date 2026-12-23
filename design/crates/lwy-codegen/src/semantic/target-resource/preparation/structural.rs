//! Ordinary structural preparation: checked graph views and the validation they borrow.
#[cfg(any(
    test,
    feature = "semantic-cpp",
    feature = "semantic-kotlin",
    feature = "semantic-rust",
    feature = "semantic-swift"
))]
pub(in crate::semantic::target_resource) mod structural_checks;
#[cfg(any(
    test,
    feature = "semantic-cpp",
    feature = "semantic-kotlin",
    feature = "semantic-rust",
    feature = "semantic-swift"
))]
pub(in crate::semantic::target_resource) mod structural_view;

#[cfg(test)]
pub(in crate::semantic::target_resource) mod structural_view_tests;
#[cfg(test)]
pub(in crate::semantic::target_resource) mod structural_work;
