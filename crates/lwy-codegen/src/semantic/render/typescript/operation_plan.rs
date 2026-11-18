//! Semantic operation planning borrows checked source facts before assigning target names.
mod plans;
#[cfg(test)]
mod tests;
pub(super) use plans::{constructors::builtin_product_constructor, model::*};
#[cfg(test)]
pub(super) use plans::{
    constructors::direct_constructors, members::members, signatures::constructors,
};
#[cfg(test)]
pub(super) use tests::{equality, lifecycle};
pub(super) fn tuple_member(
    index: usize,
    k: &mut crate::semantic::target_resource::closed_wire::Kernel<'_, '_>,
) -> Result<String, crate::semantic::target_resource::TargetResourceReadErrorV1> {
    super::names::indexed("item", index, k)
}
