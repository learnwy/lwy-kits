//! In-memory factory/body associations; no link codec or executable authority.
mod model;
mod inputs;
mod owned;
mod compare;
mod validate;
mod artifacts;
mod definitions;
mod adapters;
mod references;
mod hash_joins;
mod private_hash_engine;
mod private_hash_call;
mod pre_inputs;
pub use inputs::*;
pub use model::*;
pub use owned::{
    GeneratedBodyAdapterV1, GeneratedBodyEntryLinkV1, GeneratedBodyLinkV1,
    GeneratedBodyRepresentationV1, GeneratedPrivateHashConsumerV1, GeneratedPrivateHashEngineV1,
};
pub use pre_inputs::{GeneratedBodyFactoryRequirementV1, GeneratedBodyPreInputsV1};
pub(super) use pre_inputs::{factories as match_factories, validate as validate_pre};
pub use private_hash_call::GeneratedPrivateHashCallV1;
pub(super) use validate::admit;

#[cfg(test)]
mod tests;
