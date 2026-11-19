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
mod batch;
pub(in crate::semantic::render::typescript) use batch::{
    codec_source, codecs, native_members, operation_obligations,
};
#[cfg(test)]
pub(in crate::semantic::render::typescript) use batch::{binding_batch, type_batch};
mod factory;
pub(in crate::semantic::render::typescript) use factory::{
    attempt, factory_names, factory_source, family_source, generated_completion,
    generated_completion_v2, signature_plan,
};
#[cfg(test)]
pub(in crate::semantic::render::typescript) use factory::completion;
mod support;
pub(in crate::semantic::render::typescript) use support::{
    artifacts, builtin_sums, names, operation_plan, output_owner, work,
};
#[cfg(test)]
pub(in crate::semantic::render::typescript) use support::{finalization, test_support};

mod package;
mod driver;
pub use driver::*;
