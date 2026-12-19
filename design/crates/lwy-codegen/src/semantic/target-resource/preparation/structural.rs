//! Ordinary structural preparation: checked graph views and the validation they borrow.
pub(in crate::semantic::target_resource) mod structural_checks;
pub(in crate::semantic::target_resource) mod structural_view;

#[cfg(test)]
pub(in crate::semantic::target_resource) mod structural_view_tests;
#[cfg(test)]
pub(in crate::semantic::target_resource) mod structural_work;
