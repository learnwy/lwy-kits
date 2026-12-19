//! Binding-plan declaration association and semantic resolution: index/minor
//! checks, canonical unordered tables, declaration instantiation, association
//! validation, and convention control precedence, grouped to reduce the folder's
//! direct file count.

pub(in crate::semantic::target_binding_plan) mod declaration_association;
pub(in crate::semantic::target_binding_plan) mod declarations;
pub(in crate::semantic::target_binding_plan) mod associations;
pub(in crate::semantic::target_binding_plan) mod controls;
pub(in crate::semantic::target_binding_plan) mod admit;
pub(in crate::semantic::target_binding_plan) mod validate;
pub(in crate::semantic::target_binding_plan) mod projection;
pub(in crate::semantic::target_binding_plan) mod support;

pub use admit::*;
pub use declaration_association::*;
