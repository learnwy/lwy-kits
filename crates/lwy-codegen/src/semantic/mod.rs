//! Source-neutral structural contracts. Validation produces plans, never target source.
pub mod graph;
pub mod request;
pub mod validate;
pub mod symbol;
#[path = "codec-plan/mod.rs"]
pub mod codec_plan;
pub mod legacy;
