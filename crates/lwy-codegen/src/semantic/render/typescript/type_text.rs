//! Concrete storage syntax with exact widths and typed children.
mod declaration;
mod model;
mod payload;
pub(super) use declaration::declaration_tokens;
pub(super) use model::StorageNames;
#[cfg(test)]
mod tests;
