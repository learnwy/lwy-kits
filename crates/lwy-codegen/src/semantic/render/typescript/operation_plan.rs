//! Semantic operation planning borrows checked source facts before assigning target names.
mod constructors;
mod model;
mod members;
mod lifecycle;
mod references;
mod equality;
mod signatures;
pub(super) use constructors::builtin_product_constructor;
pub(super) use constructors::direct_constructors;
pub(super) use equality::equality;
pub(super) use lifecycle::lifecycle;
pub(super) fn tuple_member(
    index: usize,
    k: &mut crate::semantic::target_resource::closed_wire::Kernel<'_, '_>,
) -> Result<String, crate::semantic::target_resource::TargetResourceReadErrorV1> {
    super::names::indexed("item", index, k)
}
pub(super) use members::members;
pub(super) use model::*;
pub(super) use signatures::constructors;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod lifecycle_tests;
#[cfg(test)]
mod equality_tests;
