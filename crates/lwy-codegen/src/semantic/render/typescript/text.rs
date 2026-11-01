//! Flat borrowed syntax IR and measured TypeScript emission.
mod encoding;
mod emission;
mod model;
pub(super) use emission::emit_typescript_declaration_text_with_work_v1;
pub(super) use model::*;
#[cfg(test)]
pub(in crate::semantic::render::typescript) mod tests;
