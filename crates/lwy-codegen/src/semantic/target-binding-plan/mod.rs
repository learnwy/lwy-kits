//! Neutral compiler binding records and shared identity/helper primitives.
//! These records never confer a checked or executable proof.
mod identity;
mod format;
mod model;
mod declaration_association;
pub use declaration_association::*;
mod roles;
mod inputs;
mod error;
mod diagnostics;
mod wire;
mod key;
mod symbols;
#[path = "finite-helper.rs"]
mod finite_helper;
mod closure;
mod owner;
pub use error::*;
pub use finite_helper::{
    FiniteSyntaxHelperInputsV1, FiniteSyntaxHelperV1, finite_syntax_helper_with_work_v1,
};
pub use format::*;
mod validate;
mod canonical;
mod syntax;
mod declarations;
mod controls;
mod associations;
mod projection;
mod artifact;
mod admit;
pub use admit::*;
pub use identity::*;
pub use inputs::*;
pub use key::encode_concrete_binding_key_with_work_v1;
pub use model::*;
pub use owner::ResolvedTargetBindingPlanV1;
pub use roles::*;
pub use symbols::{
    BindingSymbolLocationV1, TargetBindingSymbolsV1, allocate_target_binding_symbols_with_work_v1,
};

mod pre_inputs;
mod bound_output;
pub(crate) use bound_output::publish_target_bound_types_with_work_v1;
pub use bound_output::{FinalizedTargetBoundTypesV1, SourceTargetBoundTypesV1, TargetBoundTypesV1};
pub use pre_inputs::*;

mod bound_final;

#[cfg(test)]
mod bound_output_checks;

mod semantic_inputs;
mod preparation;
pub use preparation::*;

mod generated_body;
pub use generated_body::*;
mod generated_definition;
pub use generated_definition::GeneratedDefinitionViewV1;
mod codec_runtime;
pub use codec_runtime::*;
mod generated_render_inputs;
pub use generated_render_inputs::*;

mod source_storage;
pub use source_storage::*;
