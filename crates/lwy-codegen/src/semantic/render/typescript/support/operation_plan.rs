//! Semantic operation planning borrows checked source facts before assigning target names.
mod plans;
#[cfg(test)]
mod tests;
pub(in crate::semantic::render::typescript) use plans::{
    constructors::builtin_product_constructor, model::*,
};
#[cfg(test)]
pub(in crate::semantic::render::typescript) use plans::{
    constructors::direct_constructors, members::members, signatures::constructors,
};
#[cfg(test)]
pub(in crate::semantic::render::typescript) use tests::{equality, lifecycle};
pub(in crate::semantic::render::typescript) fn tuple_member(
    index: usize,
    k: &mut crate::semantic::target_resource::wire::closed_wire::Kernel<'_, '_>,
) -> Result<String, crate::semantic::target_resource::TargetResourceReadErrorV1> {
    super::names::indexed("item", index, k)
}
