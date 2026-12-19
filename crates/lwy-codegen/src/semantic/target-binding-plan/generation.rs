//! Binding-plan generation and output: bound-type finalization, the codec
//! runtime, generated-body/definition/render inputs, preparation, source
//! storage, and semantic inputs, grouped to reduce the folder's direct file
//! count while preserving the old root re-export surface.

pub(in crate::semantic::target_binding_plan) mod bound;
pub(in crate::semantic::target_binding_plan) mod codec_runtime;
pub(in crate::semantic::target_binding_plan) mod generated_body;
pub(in crate::semantic::target_binding_plan) mod generated_definition;
pub(in crate::semantic::target_binding_plan) mod generated_render_inputs;
pub(in crate::semantic::target_binding_plan) mod preparation;
pub(in crate::semantic::target_binding_plan) mod source_storage;
pub(in crate::semantic::target_binding_plan) mod semantic_inputs;

pub use bound::*;
pub use codec_runtime::*;
pub use generated_body::*;
pub use generated_definition::GeneratedDefinitionViewV1;
pub use generated_render_inputs::*;
pub use preparation::*;
#[cfg(test)]
pub(in crate::semantic::target_binding_plan) use semantic_inputs::SemanticInputs;
pub use source_storage::*;
