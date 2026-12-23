//! Bound-type publication and finalization, grouped to reduce direct file count.

pub(in crate::semantic::target_binding_plan) mod bound_output;
pub(in crate::semantic::target_binding_plan) mod bound_final;
#[cfg(test)]
pub(in crate::semantic::target_binding_plan) mod bound_output_checks;

pub(crate) use bound_output::publish_target_bound_types_with_work_v1;
pub use bound_output::{FinalizedTargetBoundTypesV1, SourceTargetBoundTypesV1, TargetBoundTypesV1};
