//! Neutral compiler binding records and shared identity/helper primitives.
//! These records never confer a checked or executable proof.
mod plan_model;
mod resolution;
pub use resolution::*;
mod primitives;
mod closure;
mod owner;
pub use primitives::*;
pub use syntax::format::*;
mod validate;
mod syntax;
mod projection;
mod artifact;
mod admit;
pub use admit::*;
pub use owner::ResolvedTargetBindingPlanV1;
pub use plan_model::*;

mod bound;
pub use bound::*;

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
