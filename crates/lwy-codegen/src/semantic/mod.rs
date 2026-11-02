//! Source-neutral structural contracts. Validation produces plans, never target source.
pub mod graph;
#[cfg(feature = "semantic-c-source")]
pub mod native_declarations;
pub mod request;
pub mod validate;
pub mod symbol;
#[path = "codec-plan/mod.rs"]
pub mod codec_plan;
pub mod legacy;
pub mod render;
#[path = "render-control/mod.rs"]
pub mod render_control;
#[path = "target-types/mod.rs"]
pub mod target_types;
#[path = "target-resource/mod.rs"]
pub mod target_resource;
#[path = "range-protocol/mod.rs"]
pub mod range_protocol;

#[path = "target-binding-plan/mod.rs"]
pub mod target_binding_plan;

#[cfg(test)]
mod cleanup_observer;
