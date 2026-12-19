//! Wire-carrier regression tests. The whole carrier is test-only and is gated
//! behind `cfg(test)` at its declaration in the parent `wire` facade.

#[cfg(test)]
pub(in crate::semantic::target_resource) mod wire_comparison_tests;
#[cfg(test)]
pub(in crate::semantic::target_resource) mod wire_copy_tests;
#[cfg(test)]
pub(in crate::semantic::target_resource) mod wire_materialization_tests;
#[cfg(test)]
pub(in crate::semantic::target_resource) mod wire_record_sequence_tests;
#[cfg(test)]
pub(in crate::semantic::target_resource) mod wire_size_tests;
#[cfg(test)]
pub(in crate::semantic::target_resource) mod wire_static_field_tests;
