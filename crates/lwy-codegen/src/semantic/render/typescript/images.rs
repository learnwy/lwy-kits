//! TypeScript text/image emission helpers: token text, type text, and native
//! scalar/nominal/support type images, grouped to reduce the folder's direct
//! file count while keeping `typescript::<module>::` paths resolvable.

pub(in crate::semantic::render::typescript) mod text;
#[cfg(test)]
pub(in crate::semantic::render::typescript) mod type_text;
pub(in crate::semantic::render::typescript) mod native_types;
pub(in crate::semantic::render::typescript) mod scalar_image;
pub(in crate::semantic::render::typescript) mod nominal_image;
pub(in crate::semantic::render::typescript) mod representation;
pub(in crate::semantic::render::typescript) mod support_images;
pub(in crate::semantic::render::typescript) mod tokens;
