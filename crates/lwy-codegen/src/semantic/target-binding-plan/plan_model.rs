//! Core binding-plan data model: source identities, leaf/role enums, binding
//! inputs, pre-inputs, and the closed wire schema, grouped to reduce the
//! binding-plan folder's direct file count.

pub(in crate::semantic::target_binding_plan) mod identity;
pub(in crate::semantic::target_binding_plan) mod model;
pub(in crate::semantic::target_binding_plan) mod roles;
pub(in crate::semantic::target_binding_plan) mod inputs;
pub(in crate::semantic::target_binding_plan) mod pre_inputs;
pub(in crate::semantic::target_binding_plan) mod wire;

pub use identity::*;
pub use model::*;
pub use roles::*;
pub use inputs::*;
pub use pre_inputs::*;
