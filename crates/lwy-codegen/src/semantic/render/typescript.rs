//! TypeScript target emission. Provisional IR stays internal to this renderer.
mod control;
pub(in crate::semantic::render::typescript) use control::{
    actual_role, actual_signature, range_ir, role_ir, role_text,
};
#[cfg(test)]
pub(in crate::semantic::render::typescript) use control::{
    actual_control, control_ir, control_text,
};
mod images;
pub(in crate::semantic::render::typescript) use images::{
    native_types, nominal_image, representation, scalar_image, support_images, text, tokens,
};
#[cfg(test)]
pub(in crate::semantic::render::typescript) use images::type_text;
mod codecs;
mod codec_source;
mod attempt;
mod artifacts;
#[cfg(test)]
mod finalization;
mod names;
#[cfg(test)]
mod binding_batch;
#[cfg(test)]
mod type_batch;
mod output_owner;
#[cfg(test)]
mod completion;
mod factory_source;
mod family_source;
mod factory_names;
mod generated_completion;
mod generated_completion_v2;
mod signature_plan;
mod native_members;
mod operation_obligations;
mod operation_plan;
mod builtin_sums;
#[cfg(test)]
mod test_support;

mod package;
mod driver;
pub use driver::*;

mod work;
