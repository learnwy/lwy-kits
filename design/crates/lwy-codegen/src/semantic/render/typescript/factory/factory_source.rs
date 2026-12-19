//! Real registered leaf factories. Every body calls its own scope-resolved port.
mod checks;
mod emit;
mod model;
mod syntax;
pub(in crate::semantic::render::typescript) use emit::emit;
#[cfg(test)]
pub(in crate::semantic::render::typescript) use emit::native_helper::hash as hash_tokens;
pub(in crate::semantic::render::typescript) use model::*;
#[cfg(test)]
mod tests;
