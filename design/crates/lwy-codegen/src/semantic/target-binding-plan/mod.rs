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
mod syntax;
pub use owner::ResolvedTargetBindingPlanV1;
pub use plan_model::*;

mod generation;
pub use generation::*;
