//! In-memory factory/body associations; no link codec or executable authority.
mod model;
mod inputs;
pub(in crate::semantic::target_binding_plan) mod owned;
pub(in crate::semantic::target_binding_plan) mod checks;
pub(in crate::semantic::target_binding_plan) mod codec;
pub(in crate::semantic::target_binding_plan) mod private_hash;
pub(in crate::semantic::target_binding_plan) mod admission;

// Verification modules whose full paths are shared outside generated_body.
pub(in crate::semantic::target_binding_plan) use checks::{artifacts, compare};
// The original codec key module path is used directly by the codec_runtime carrier.
pub(in crate::semantic::target_binding_plan) use codec::original_codec_keys;

pub use admission::pre_inputs::{GeneratedBodyFactoryRequirementV1, GeneratedBodyPreInputsV1};
pub(in crate::semantic::target_binding_plan) use admission::pre_inputs::{factories as match_factories, validate as validate_pre};
pub(in crate::semantic::target_binding_plan) use admission::validate::{admit, admit_direct_subset};
pub(in crate::semantic::target_binding_plan) use checks::adapters::prepared as validate_direct_adapter;
pub(in crate::semantic::target_binding_plan) use codec::original_codec_keys::family_key as original_codec_family_key;
pub(in crate::semantic::target_binding_plan) use codec::original_codec_keys::keys as original_codec_keys;
pub(in crate::semantic::target_binding_plan) use codec::original_codec_links::verify as verify_original_codec_links;
pub use inputs::*;
pub use model::*;
pub use owned::{
    GeneratedBodyAdapterV1, GeneratedBodyEntryLinkV1, GeneratedBodyLinkV1,
    GeneratedBodyRepresentationV1, GeneratedPrivateHashConsumerV1, GeneratedPrivateHashEngineV1,
};
pub use private_hash::private_hash_call::GeneratedPrivateHashCallV1;

#[cfg(test)]
mod tests;
