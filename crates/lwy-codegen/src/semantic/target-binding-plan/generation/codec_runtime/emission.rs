//! Actual V2 output and candidate associations retain their independently selected port kind.
use super::*;
use crate::semantic::{
    graph::Revision,
    target_binding_plan::{
        BindingControlPlanV1, GeneratedBodyDeclarationV1, GeneratedBodyEntryV1,
        GeneratedBodyFactoryInputV1, GeneratedBodySignatureV1, GeneratedFactoryLinkCapabilityV1,
        GeneratedPrivateHashEngineEmissionV1,
    },
    target_resource::{CodecRuntimeCallSiteV1, CodecRuntimeImportV1, TargetRequestBindingV1},
    target_types::ProfileId,
};

/// Typed emitter facts, separate from the original definition and proposed link.
#[derive(Clone, Copy)]
pub struct GeneratedBodyEmissionV2<'a> {
    /// Actual canonical operation identity.
    pub entry: GeneratedBodyEntryV1<'a>,
    /// Actual compiler signature derived by the emitter.
    pub signature: GeneratedBodySignatureV1<'a>,
    /// Actual public factory declaration.
    pub factory: &'a GeneratedBodyDeclarationV1,
    /// Actual implementation declaration and measured span.
    pub implementation: &'a GeneratedBodyDeclarationV1,
    /// Actual registered compiler symbol, separate from its implementation declaration.
    pub compiler_symbol: &'a crate::semantic::symbol::EmittedSymbol,
    /// Actual registration span measured for that compiler symbol.
    pub compiler_span: &'a crate::semantic::request::ByteRange,
    /// Actual returned member path.
    pub member_path: &'a [String],
    /// Actual direct or Codec-specific wrapper.
    pub wrapper: GeneratedBodyAdapterInputV2<'a>,
    /// Actual direct or Codec-specific helper ports.
    pub helpers: &'a [GeneratedBodyAdapterInputV2<'a>],
    /// Actual frame/control plan, where required.
    pub control: Option<&'a BindingControlPlanV1>,
    /// Existing private-hash engine facts for direct Hash operations.
    pub private_hash: Option<&'a GeneratedPrivateHashEngineEmissionV1<'a>>,
    /// Facade uses measured by the typed emitter in this implementation.
    pub codec_calls: &'a [CodecRuntimeCallSiteV1],
}

/// Proposed association for one returned entry; it is not an emitter fact.
#[derive(Clone, Copy)]
pub struct GeneratedBodyEntryLinkInputV2<'a> {
    /// Original canonical entry identity.
    pub entry: GeneratedBodyEntryV1<'a>,
    /// Proposed exact compiler signature.
    pub signature: GeneratedBodySignatureV1<'a>,
    /// Proposed actual implementation declaration.
    pub implementation: &'a GeneratedBodyDeclarationV1,
    /// Proposed fixed returned member path.
    pub member_path: &'a [String],
    /// Proposed selected wrapper, retaining its port kind.
    pub wrapper: GeneratedBodyAdapterInputV2<'a>,
    /// Complete proposed selected helper ports.
    pub helpers: &'a [GeneratedBodyAdapterInputV2<'a>],
    /// Existing control association.
    pub control: Option<&'a BindingControlPlanV1>,
    /// Existing direct private-hash association.
    pub private_hash: Option<&'a GeneratedPrivateHashEngineEmissionV1<'a>>,
}

/// Complete candidate entry table for one actual factory.
#[derive(Clone, Copy)]
pub struct GeneratedBodyLinkInputV2<'a> {
    /// Original request/input binding.
    pub binding: &'a TargetRequestBindingV1,
    /// Original selected profile.
    pub profile: &'a ProfileId,
    /// Original selected factory-link contract.
    pub contract: &'a Revision,
    /// Original required factory-link capability.
    pub capability: &'a GeneratedFactoryLinkCapabilityV1,
    /// Actual public factory declaration.
    pub factory: &'a GeneratedBodyDeclarationV1,
    /// Complete proposed returned entry set.
    pub entries: &'a [GeneratedBodyEntryLinkInputV2<'a>],
}

/// Original requirements, actual output and candidate links have distinct owners.
#[derive(Clone, Copy)]
pub struct GeneratedBodyAdmissionV2<'a> {
    /// Independently retained original requirements.
    pub original: &'a GeneratedBodyPreInputsV2<'a>,
    /// Actual emitted factories, including existing direct private-hash facts.
    pub factories: &'a [GeneratedBodyFactoryInputV1<'a>],
    /// Actual independently retained typed output records.
    pub emissions: &'a [GeneratedBodyEmissionV2<'a>],
    /// Complete proposed links.
    pub links: &'a [GeneratedBodyLinkInputV2<'a>],
    /// Actual measured facade import records.
    pub codec_imports: &'a [CodecRuntimeImportV1],
}
