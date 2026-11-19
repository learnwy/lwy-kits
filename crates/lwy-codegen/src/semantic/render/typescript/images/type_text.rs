//! Concrete storage syntax with exact widths and typed children.
mod declaration;
mod model;
mod payload;
pub(in crate::semantic::render::typescript) use declaration::declaration_tokens;
pub(in crate::semantic::render::typescript) use model::StorageNames;
#[cfg(test)]
mod tests;
