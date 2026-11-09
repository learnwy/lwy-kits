//! Semantic operation planning borrows checked source facts before assigning target names.
mod constructors;
mod model;
#[cfg(test)]
mod members;
#[cfg(test)]
mod lifecycle;
#[cfg(test)]
mod references;
#[cfg(test)]
mod equality;
#[cfg(test)]
mod signatures;
pub(super) use constructors::builtin_product_constructor;
#[cfg(test)]
pub(super) use constructors::direct_constructors;
#[cfg(test)]
pub(super) use equality::equality;
#[cfg(test)]
pub(super) use lifecycle::lifecycle;
pub(super) fn tuple_member(
    index: usize,
    k: &mut crate::semantic::target_resource::closed_wire::Kernel<'_, '_>,
) -> Result<String, crate::semantic::target_resource::TargetResourceReadErrorV1> {
    super::names::indexed("item", index, k)
}
#[cfg(test)]
pub(super) use members::members;
pub(super) use model::*;
#[cfg(test)]
pub(super) use signatures::constructors;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod lifecycle_tests;
#[cfg(test)]
mod equality_tests;
