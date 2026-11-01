//! Genuine public binder families, selected in dependency order.
mod model;
mod operations;
mod profile;
mod selection;
mod syntax;
mod recursion;
mod sums;
mod protocols;
mod outcome;
mod binding_type;
mod builtin_cases;
pub(super) use binding_type::binding_type;
pub(super) use builtin_cases::{case as builtin_case, member as builtin_member};
pub(super) use model::*;
pub(super) use operations::{check_operation, helper, supports_validation};
pub(super) use profile::{declarations, profile, tuple_names};
pub(super) use recursion::registrations;
pub(super) use syntax::{integer_kind, representation as value_representation};

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tuple_tests;
