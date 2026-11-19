//! Binding-plan declaration association and semantic resolution: index/minor
//! checks, canonical unordered tables, declaration instantiation, association
//! validation, and convention control precedence, grouped to reduce the folder's
//! direct file count. The facade keeps every `super::<member>::` path that other
//! modules relied on resolvable through the parent glob.

pub(in crate::semantic::target_binding_plan) mod declaration_association;
pub(in crate::semantic::target_binding_plan) mod canonical;
pub(in crate::semantic::target_binding_plan) mod declarations;
pub(in crate::semantic::target_binding_plan) mod associations;
pub(in crate::semantic::target_binding_plan) mod controls;

pub use declaration_association::*;
