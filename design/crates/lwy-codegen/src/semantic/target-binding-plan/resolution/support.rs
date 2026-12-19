//! Shared resolution support: canonical unordered-table normalization and the
//! common artifact media/origin helpers, grouped to keep the resolution carrier
//! within the folder's direct-file cap.

pub(in crate::semantic::target_binding_plan) mod canonical;
pub(in crate::semantic::target_binding_plan) mod artifact;
