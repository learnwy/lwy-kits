//! Independent pre-emission facts; no final resource or generated artifact is fabricated.
use super::super::*;
use crate::semantic::{graph::*, request::*, target_resource::*, target_types::*, validate::*};
/// Immutable independently supplied facts before any declaration is emitted.
#[derive(Clone, Copy)]
pub struct TargetBindingPreInputsV1<'a> {
    /// Exact accepted target-binding revision from outside the product.
    pub contract: &'a Revision,
    /// Exact originating request/input binding.
    pub binding: &'a TargetRequestBindingV1,
    /// Independently admitted library source identity.
    pub library: &'a PackageInstanceId,
    /// Independently admitted strict bundle content.
    pub bundle_content: &'a Digest,
    /// Original complete builtin metadata, retaining absent signatures and categories.
    pub builtins: &'a [BindingBuiltinInputV1<'a>],
    /// Exact actual builtin constructor declarations for source-shape projection.
    pub constructors: &'a [BindingConstructorInputV1<'a>],
    /// Actual admitted native protocol resources and member definitions.
    pub native_events: &'a [BindingNativeEventInputV1<'a>],
    /// Full actual catalogue classifications from the producer.
    pub index: &'a [LeafDispositionV1],
    /// Complete canonical leaf set from the first authoritative catalogue.
    pub catalogue_leaves: &'a [String],
    /// Complete canonical leaf set from the second authoritative catalogue.
    pub grammar_leaves: &'a [String],
    /// Actual source-resource path/digest closure.
    pub resources: &'a [SourceResourceRefV1],
    /// Complete selected concrete operations, independently supplied by LOWER.
    pub operations: &'a [BindingOperationInputV1<'a>],
    /// Admitted source template argument projection.
    pub declarations: &'a [BindingDeclarationInputV1<'a>],
    /// Actual concrete logical/source target type map.
    pub types: &'a [BindingTypeInputV1<'a>],
    /// Actual scalar source identities.
    pub scalars: &'a [BindingScalarInputV1<'a>],
    /// Actual Array source constructor declaration.
    pub array: &'a RenderSymbolId,
    /// Actual Result source declaration.
    pub result: &'a RenderSymbolId,
    /// Actual SizeError source declaration.
    pub size_error: &'a RenderSymbolId,
    /// Actual independently selected target/profile name and path ceilings.
    pub name_limits: BindingNameLimitsV1,
    /// Exact selected package/profile/module/dependency limits.
    pub package: &'a TargetPackagePlanV1,
    /// Complete actual helper contracts, including projected syntax helpers.
    pub helpers: &'a [HelperContract],
    /// Complete actual finite syntax helper bodies.
    pub finite_helpers: &'a [BindingFiniteHelperInputV1<'a>],
    /// Complete target/profile transformed namespace occupied by foreign exports.
    pub occupied: &'a [BindingOccupiedNameV1],
    /// Finite selected dependency bytes only; no discovery or I/O fallback.
    pub dependency_artifacts: &'a dyn TargetArtifactBytesV1,
}
impl<'a> TargetBindingPreInputsV1<'a> {
    pub(in crate::semantic::target_binding_plan) fn final_inputs<'s>(
        &'s self,
        assembly: PreparedTargetTypesViewV1<'s>,
        declarations: &'s [BindingArtifactInputV1<'s>],
    ) -> TargetBindingInputsV1<'s>
    where
        'a: 's,
    {
        TargetBindingInputsV1 {
            contract: self.contract,
            binding: self.binding,
            library: self.library,
            bundle_content: self.bundle_content,
            builtins: self.builtins,
            constructors: self.constructors,
            native_events: self.native_events,
            index: self.index,
            catalogue_leaves: self.catalogue_leaves,
            grammar_leaves: self.grammar_leaves,
            resources: self.resources,
            operations: self.operations,
            declarations: self.declarations,
            types: self.types,
            scalars: self.scalars,
            array: self.array,
            result: self.result,
            size_error: self.size_error,
            name_limits: self.name_limits,
            package: self.package,
            helpers: self.helpers,
            finite_helpers: self.finite_helpers,
            occupied: self.occupied,
            resource: assembly.resource,
            resource_artifact: assembly.resource_artifact,
            artifacts: assembly.artifacts,
            declarations_in_artifacts: declarations,
        }
    }
}
/// Exact immutable plan and independent producer facts for a bound renderer.
pub struct TargetBindingRenderInputV1<'a> {
    /// Candidate neutral plan, never checked/source authority.
    pub plan: &'a TargetBindingPlanV1,
    /// Independently supplied expected facts.
    pub facts: &'a TargetBindingPreInputsV1<'a>,
    /// Confined emitted plan path.
    pub artifact_path: &'a str,
}
/// Structural bound entry options retain all existing ordinary rendering inputs.
pub struct TargetBoundRenderOptionsV1<'a> {
    /// Existing target package/helper/layout selection.
    pub structural: &'a TargetRenderOptionsV1,
    /// Exact outer attempt binding.
    pub binding: &'a TargetRequestBindingV1,
    /// Complete supplied declarations and support bodies.
    pub resource_inputs: &'a TargetResourceInputsV1,
    /// Original independently approved non-value support selection.
    pub internal_hasher: Option<&'a InternalHasherSupportInputsV1<'a>>,
    /// Required complete neutral binding input.
    pub binding_input: TargetBindingRenderInputV1<'a>,
}
/// Source options borrow the original control-containing options object.
pub struct SourceTargetBoundRenderOptionsV1<'a> {
    /// The original source options, including its exact control object.
    pub source: &'a SourceTargetRenderOptionsV1<'a>,
    /// Required complete neutral binding input.
    pub binding_input: TargetBindingRenderInputV1<'a>,
}
/// Call-bounded inputs for semantic preparation under the original work owner.
pub struct TargetBindingPreContextV1<'a> {
    /// Exact borrowed request.
    pub request: &'a TypeEmissionRequest,
    /// Selected target package/helper/layout options.
    pub structural: &'a TargetRenderOptionsV1,
    /// Exact outer binding.
    pub binding: &'a TargetRequestBindingV1,
    /// Supplied declaration/support closure.
    pub resource_inputs: &'a TargetResourceInputsV1,
    /// Same original selection, admitted before definition allocation.
    pub internal_hasher: Option<&'a InternalHasherSupportInputsV1<'a>>,
    /// Existing trusted validation metadata.
    pub validation: &'a RenderValidationContext,
    /// Independent pre-emission facts.
    pub facts: &'a TargetBindingPreInputsV1<'a>,
    /// Confined plan path.
    pub artifact_path: &'a str,
}
