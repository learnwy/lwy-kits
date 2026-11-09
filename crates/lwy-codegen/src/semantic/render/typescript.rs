//! TypeScript target emission. Provisional IR stays internal to this renderer.
mod text;
mod codecs;
mod codec_source;
mod role_ir;
mod attempt;
mod representation;
mod role_text;
#[cfg(test)]
mod control_ir;
// Remove once Range emission consumes the attached binding and integer domain under original Work.
#[expect(
    dead_code,
    reason = "Retain the deferred Range planner and exact integer and factory facts."
)]
mod range_ir;
mod artifacts;
#[cfg(test)]
mod finalization;
mod names;
mod actual_role;
#[cfg(test)]
mod actual_control;
mod tokens;
#[cfg(test)]
mod type_text;
#[cfg(test)]
mod control_text;
#[cfg(test)]
mod binding_batch;
#[cfg(test)]
mod type_batch;
mod output_owner;
#[cfg(test)]
mod completion;
mod factory_source;
mod native_types;
mod scalar_image;
mod family_source;
mod factory_names;
mod generated_completion;
mod generated_completion_v2;
mod actual_signature;
mod signature_plan;
mod native_members;
mod nominal_image;
mod support_images;
mod operation_obligations;
mod operation_plan;
mod builtin_sums;
#[cfg(test)]
mod test_support;

mod package;
mod driver;
pub use driver::*;

mod work;
