//! TypeScript target emission. Provisional IR stays internal to this renderer.
mod control;
#[cfg(test)]
pub(in crate::semantic::render::typescript) use control::{
    actual_control, control_ir, control_text, range_ir,
};
pub(in crate::semantic::render::typescript) use control::{
    actual_role, actual_signature, role_ir, role_text,
};
mod images;
#[cfg(test)]
pub(in crate::semantic::render::typescript) use images::type_text;
pub(in crate::semantic::render::typescript) use images::{
    native_types, nominal_image, representation, scalar_image, support_images, text, tokens,
};
mod batch;
pub(in crate::semantic::render::typescript) use batch::{
    codec_source, codecs, native_members, operation_obligations,
};
mod factory;
#[cfg(test)]
pub(in crate::semantic::render::typescript) use factory::completion;
pub(in crate::semantic::render::typescript) use factory::{
    attempt, factory_names, factory_source, family_source, generated_completion,
    generated_completion_v2, signature_plan,
};
mod support;
pub(in crate::semantic::render::typescript) use support::{
    artifacts, builtin_sums, names, operation_plan, output_owner, work,
};

mod package;
mod driver;
pub use driver::*;
