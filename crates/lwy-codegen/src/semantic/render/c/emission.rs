//! C17 source writing: the [`emit::Emitter`] orchestration and its scalar,
//! accessor, and union-case implementation blocks. The value, schema, product,
//! and codec_group impl blocks remain private path-based submodules of `emit`.
//! Grouped to keep the `c` folder within the source-file cap; members stay
//! visible to the `c` renderer exactly as before.
pub(in crate::semantic::render::c) mod accessor;
pub(in crate::semantic::render::c) mod case;
pub(in crate::semantic::render::c) mod emit;
pub(in crate::semantic::render::c) mod scalar;

pub use emit::{render_c, render_c_with_context};
