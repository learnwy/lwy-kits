//! Expected producer selections, candidate links and actual emitter records are separate.
use super::super::super::*;
use super::*;
use crate::semantic::{graph::*, request::*, target_types::*};

/// Independent typed value-owner representation selection.
#[derive(Clone, Copy)]
pub struct GeneratedBodyRepresentationInputV1<'a> {
    /// Exact argument/result position's existing typed value.
    pub value: GeneratedBodyValueV1<'a>,
    /// Actual selected representation revision.
    pub revision: &'a Revision,
    /// Actual public value-owner binding with signature and ABI.
    pub binding: &'a TargetHelperBindingV1,
}

/// Selected public APP wrapper or helper port and its full typed projection.
#[derive(Clone, Copy)]
pub struct GeneratedBodyAdapterInputV1<'a> {
    /// Actual public package/export/declaration/ABI selection.
    pub binding: &'a TargetHelperBindingV1,
    /// Exact context-first typed port signature.
    pub signature: GeneratedBodySignatureV1<'a>,
    /// Ordered argument representations followed by exactly one return representation.
    pub representations: &'a [GeneratedBodyRepresentationInputV1<'a>],
}

/// Independently selected complete entry definition; no emitted spans are inferred.
#[derive(Clone, Copy)]
pub struct GeneratedBodyDefinitionV1<'a> {
    /// Required canonical binding or existing type-operation identity.
    pub entry: GeneratedBodyEntryV1<'a>,
    /// Required exact original compiler signature.
    pub signature: GeneratedBodySignatureV1<'a>,
    /// Independently selected public factory export.
    pub factory: &'a TargetSymbol,
    /// Independently selected concrete implementation declaration.
    pub implementation: &'a TargetSymbol,
    /// Exact fixed returned member path.
    pub member_path: &'a [String],
    /// Independently approved wrapper selection, distinct from the implementation.
    pub wrapper: GeneratedBodyAdapterInputV1<'a>,
    /// Complete selected helper ports for this entry.
    pub helpers: &'a [GeneratedBodyAdapterInputV1<'a>],
    /// Exact existing frame/channel/control association for framed binding roles.
    pub control: Option<&'a BindingControlPlanV1>,
    /// Required real source provenance for this entry implementation.
    pub origin: OriginId,
}

/// Actual target emission IR, supplied independently of candidate links/definitions.
#[derive(Clone, Copy)]
pub struct GeneratedBodyEmissionV1<'a> {
    /// Actual emitted operation and role.
    pub entry: GeneratedBodyEntryV1<'a>,
    /// Actual emitted compiler signature.
    pub signature: GeneratedBodySignatureV1<'a>,
    /// Actual public factory declaration.
    pub factory: &'a GeneratedBodyDeclarationV1,
    /// Actual concrete implementation declaration.
    pub implementation: &'a GeneratedBodyDeclarationV1,
    /// Actual fixed registration-member path in the returned module.
    pub member_path: &'a [String],
    /// Actual emitted wrapper association.
    pub wrapper: GeneratedBodyAdapterInputV1<'a>,
    /// Actual emitted helper-port associations.
    pub helpers: &'a [GeneratedBodyAdapterInputV1<'a>],
    /// Actual emitted control/frame/channel association.
    pub control: Option<&'a BindingControlPlanV1>,
    /// Actual private engine registration; present exactly for HashInternal.
    pub private_hash: Option<&'a GeneratedPrivateHashEngineEmissionV1<'a>>,
}

/// Candidate entry association inside one actual factory module.
#[derive(Clone, Copy)]
pub struct GeneratedBodyEntryLinkInputV1<'a> {
    /// Exact canonical entry identity.
    pub entry: GeneratedBodyEntryV1<'a>,
    /// Exact unchanged compiler signature.
    pub signature: GeneratedBodySignatureV1<'a>,
    /// Actual emitted implementation.
    pub implementation: &'a GeneratedBodyDeclarationV1,
    /// Finite fixed returned member path, never executable instructions.
    pub member_path: &'a [String],
    /// Approved actual wrapper association.
    pub wrapper: GeneratedBodyAdapterInputV1<'a>,
    /// Complete selected actual helper ports.
    pub helpers: &'a [GeneratedBodyAdapterInputV1<'a>],
    /// Complete existing typed control association.
    pub control: Option<&'a BindingControlPlanV1>,
    /// Actual private engine registration; present exactly for HashInternal.
    pub private_hash: Option<&'a GeneratedPrivateHashEngineEmissionV1<'a>>,
}

/// Candidate factory module and its complete ordered entry associations.
#[derive(Clone, Copy)]
pub struct GeneratedBodyLinkInputV1<'a> {
    /// Exact original request binding.
    pub binding: &'a crate::semantic::target_resource::TargetRequestBindingV1,
    /// Actual independently selected profile.
    pub profile: &'a ProfileId,
    /// Actual body-link contract revision.
    pub contract: &'a Revision,
    /// Actual selected required capability.
    pub capability: &'a GeneratedFactoryLinkCapabilityV1,
    /// Actual factory export, separate from implementation and wrapper.
    pub factory: &'a GeneratedBodyDeclarationV1,
    /// Complete entries returned by this actual factory; empty modules still carry the factory.
    pub entries: &'a [GeneratedBodyEntryLinkInputV1<'a>],
}

/// Independent selected factory export and actual typed factory emission record.
#[derive(Clone, Copy)]
pub struct GeneratedBodyFactoryInputV1<'a> {
    /// Immutable statements emitted from original typed collection/cell operands.
    pub private_hash_calls: &'a [GeneratedPrivateHashCallV1<'a>],
    /// Public export selected independently of the candidate.
    pub export: &'a TargetSymbol,
    /// Factory signature/registration contract recorded by the actual typed emitter.
    pub signature_contract: &'a Revision,
    /// Actual factory declaration from target emission IR.
    pub declaration: &'a GeneratedBodyDeclarationV1,
}

/// Explicit executable-profile finalization inputs; all supplied bytes stay finite.
#[derive(Clone, Copy)]
pub struct GeneratedBodyAdmissionV1<'a> {
    /// Independently selected profile and required capability.
    pub profile: &'a GeneratedBodyProfileV1<'a>,
    /// Complete independent factory selections and actual typed declarations.
    pub factories: &'a [GeneratedBodyFactoryInputV1<'a>],
    /// Complete independently selected entry set, not extracted from the candidate.
    pub definitions: &'a [GeneratedBodyDefinitionV1<'a>],
    /// Actual independently retained target emission IR.
    pub emissions: &'a [GeneratedBodyEmissionV1<'a>],
    /// Complete candidate links.
    pub links: &'a [GeneratedBodyLinkInputV1<'a>],
    /// Independently approved actual wrapper bindings.
    pub wrappers: &'a [GeneratedBodyAdapterInputV1<'a>],
    /// Independently approved actual helper-port bindings.
    pub helpers: &'a [GeneratedBodyAdapterInputV1<'a>],
    /// Independently approved actual value-owner representations.
    pub representations: &'a [GeneratedBodyRepresentationInputV1<'a>],
    /// Complete selected public contracts, already frozen in the original request.
    pub contracts: &'a [HelperContract],
}

/// Actual collection edge consuming one private receiver Hash cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeneratedPrivateHashConsumerKindV1 {
    /// A Map's original key receiver.
    MapKey,
    /// A Set's original element receiver.
    SetElement,
}
/// Retained actual call operands and span for one collection attachment.
#[derive(Clone, Copy)]
pub struct GeneratedPrivateHashConsumerEmissionV1<'a> {
    /// Original Graph collection identity.
    pub collection: TypeId,
    /// Exact original key/element edge.
    pub kind: GeneratedPrivateHashConsumerKindV1,
    /// Actual factory containing the attachment call.
    pub factory: &'a GeneratedBodyDeclarationV1,
    /// Exact same private cell compiler path selected for this receiver.
    pub member_path: &'a [String],
    /// Frozen actual public usePrivateHash port.
    pub attachment: &'a TargetHelperBindingV1,
    /// Actual call span in that factory artifact.
    pub span: &'a crate::semantic::request::ByteRange,
}
/// Actual private registration and its same-cell collection consumers.
#[derive(Clone, Copy)]
pub struct GeneratedPrivateHashEngineEmissionV1<'a> {
    /// Actual privateHash registration adapter.
    pub registration: GeneratedBodyAdapterInputV1<'a>,
    /// Actual original borrowed receiver representation.
    pub receiver: GeneratedBodyRepresentationInputV1<'a>,
    /// Actual retained borrow-only hasher issuer/revision.
    pub issuer: GeneratedBodyRepresentationInputV1<'a>,
    /// Actual sole hashContribution helper.
    pub contribution: GeneratedBodyAdapterInputV1<'a>,
    /// Actual private registration span.
    pub registration_span: &'a crate::semantic::request::ByteRange,
    /// Complete actual original collection edges for this private receiver.
    pub consumers: &'a [GeneratedPrivateHashConsumerEmissionV1<'a>],
}
