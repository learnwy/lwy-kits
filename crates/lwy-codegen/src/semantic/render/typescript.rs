//! TypeScript target emission. Provisional IR stays internal to this renderer.
mod text;
mod codecs;
mod codec_source;
mod role_ir;
mod attempt;
mod representation;
mod role_text;
mod control_ir;
mod range_ir;
mod artifacts;
mod finalization;
mod names;
mod actual_role;
mod actual_control;
mod tokens;
mod type_text;
mod control_text;
mod binding_batch;
mod type_batch;
mod output_owner;
mod completion;
mod factory_source;
mod native_types;
mod scalar_image;
mod family_source;
mod factory_names;
mod generated_completion;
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
