//! In-memory factory/body associations; no link codec or executable authority.
mod model;
mod inputs;
pub(in crate::semantic::target_binding_plan) mod owned;
pub(in crate::semantic::target_binding_plan) mod compare;
mod validate;
pub(in crate::semantic::target_binding_plan) mod artifacts;
mod definitions;
mod adapters;
pub(super) use adapters::prepared as validate_direct_adapter;
mod references;
mod hash_joins;
mod private_hash_engine;
mod private_hash_call;
mod pre_inputs;
mod original_codec_links;
pub(in crate::semantic::target_binding_plan) mod original_codec_keys;
pub use inputs::*;
pub use model::*;
pub(super) use original_codec_keys::family_key as original_codec_family_key;
pub(super) use original_codec_keys::keys as original_codec_keys;
pub(super) use original_codec_links::verify as verify_original_codec_links;
pub use owned::{
    GeneratedBodyAdapterV1, GeneratedBodyEntryLinkV1, GeneratedBodyLinkV1,
    GeneratedBodyRepresentationV1, GeneratedPrivateHashConsumerV1, GeneratedPrivateHashEngineV1,
};
pub use pre_inputs::{GeneratedBodyFactoryRequirementV1, GeneratedBodyPreInputsV1};
pub(super) use pre_inputs::{factories as match_factories, validate as validate_pre};
pub use private_hash_call::GeneratedPrivateHashCallV1;
pub(super) use validate::{admit, admit_direct_subset};

#[cfg(test)]
mod tests;
