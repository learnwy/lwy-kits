//! Independent V2 producer inputs keep direct and Codec associations distinct.
use super::*;
use crate::semantic::{
    graph::OriginId,
    request::{HelperContract, HelperRequirement},
    target_binding_plan::{
        BindingControlPlanV1, GeneratedBodyAdapterInputV1, GeneratedBodyEntryV1,
        GeneratedBodyFactoryRequirementV1, GeneratedBodyProfileV1,
        GeneratedBodyRepresentationInputV1, GeneratedBodySignatureV1,
    },
    target_types::TargetSymbol,
};

/// Independently approved direct or Codec-specific callable path.
#[derive(Clone, Copy)]
pub enum GeneratedBodyAdapterInputV2<'a> {
    /// Unchanged strict direct-helper selection.
    DirectV1(GeneratedBodyAdapterInputV1<'a>),
    /// Source declaration, selected ABI and returned-callable recipe.
    CodecV1(&'a CodecImplementationBindingV1),
}

/// Independently approved direct or Codec-specific representation.
#[derive(Clone, Copy)]
pub enum GeneratedBodyRepresentationInputV2<'a> {
    /// Unchanged strict direct representation.
    DirectV1(GeneratedBodyRepresentationInputV1<'a>),
    /// Exact Codec source position and current-run owner.
    CodecV1(&'a CodecRepresentationBindingV1),
}

/// One original entry, before emission and without inferred executable membership.
#[derive(Clone, Copy)]
pub struct GeneratedBodyDefinitionV2<'a> {
    /// Original canonical operation identity.
    pub entry: GeneratedBodyEntryV1<'a>,
    /// Original concrete compiler signature.
    pub signature: GeneratedBodySignatureV1<'a>,
    /// Independently selected output factory.
    pub factory: &'a TargetSymbol,
    /// Independently selected output implementation.
    pub implementation: &'a TargetSymbol,
    /// Exact returned member path.
    pub member_path: &'a [String],
    /// The actual selected wrapper path.
    pub wrapper: GeneratedBodyAdapterInputV2<'a>,
    /// Exact selected direct or Codec implementation requirements.
    pub helpers: &'a [GeneratedBodyAdapterInputV2<'a>],
    /// Existing control plan for framed operations.
    pub control: Option<&'a BindingControlPlanV1>,
    /// Original source provenance.
    pub origin: OriginId,
}

/// Original selected ABI, requirements and frozen declarations before any output exists.
pub struct GeneratedBodyPreInputsV2<'a> {
    /// Actual independently selected executable profile.
    pub profile: &'a GeneratedBodyProfileV1<'a>,
    /// Original finite factory selections.
    pub factories: &'a [GeneratedBodyFactoryRequirementV1<'a>],
    /// Original complete definitions and signatures.
    pub definitions: &'a [GeneratedBodyDefinitionV2<'a>],
    /// Original approved wrapper paths.
    pub wrappers: &'a [GeneratedBodyAdapterInputV2<'a>],
    /// Original approved helper paths.
    pub helpers: &'a [GeneratedBodyAdapterInputV2<'a>],
    /// Original approved representation positions.
    pub representations: &'a [GeneratedBodyRepresentationInputV2<'a>],
    /// Frozen source helper closure; H-WIRE remains its own declaration.
    pub contracts: &'a [HelperContract],
    /// Independently selected original helper requirements, including static closure.
    pub requirements: &'a [HelperRequirement],
    /// Separately selected public runtime ABI and executable dependency pins.
    pub codec_runtime: &'a CodecRuntimeAbiV1,
}

/// Executable V2 profile alongside the unchanged structural/binding options.
pub struct TargetGeneratedBoundRenderOptionsV2<'a> {
    /// Original structural and neutral binding options.
    pub bound: &'a crate::semantic::target_binding_plan::TargetBoundRenderOptionsV1<'a>,
    /// Independently selected V2 body inputs.
    pub body: &'a GeneratedBodyPreInputsV2<'a>,
}
/// Source-controlled V2 options retain the original control-containing object.
pub struct SourceTargetGeneratedBoundRenderOptionsV2<'a> {
    /// Original source attempt and binding inputs.
    pub bound: &'a crate::semantic::target_binding_plan::SourceTargetBoundRenderOptionsV1<'a>,
    /// Original immutable V2 requirements, selected before emission.
    pub body: &'a GeneratedBodyPreInputsV2<'a>,
}
