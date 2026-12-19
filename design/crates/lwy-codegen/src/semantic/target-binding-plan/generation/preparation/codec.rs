//! Original Codec requirements and verified target associations.
use super::super::super::{error, generated_body};
use super::*;

impl PreparedTargetBindingV1<'_> {
    pub(in crate::semantic::target_binding_plan) fn admit_generated_body_v2_with_work(
        &self,
        assembly: &PreparedTargetTypesV1,
        declarations: &[BindingArtifactInputV1<'_>],
        body: &GeneratedBodyAdmissionV2<'_>,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<GeneratedBodyProofV2, SourceTypeRenderErrorV1> {
        self.validate_generated_pre_inputs_with_work_v2(body.original, owner)?;
        let codec = assembly.codec_runtime_with_work(owner)?.ok_or_else(|| {
            SourceTypeRenderErrorV1::Rejected(error::rejected(R::MissingReference.into()))
        })?;
        let actual = assembly.read_with_work(owner)?;
        let inputs = self.context.facts.final_inputs(actual, declarations);
        owner.with_wire(
            self.context.request,
            |k| {
                super::super::super::codec_runtime::admit_v2(
                    self.plan.get(),
                    &inputs,
                    body,
                    codec,
                    k,
                )
            },
            error::rejected,
        )
    }
    /// Validate V2 source selection and every genuine legacy direct selection before emission.
    pub fn validate_generated_pre_inputs_with_work_v2(
        &self,
        body: &GeneratedBodyPreInputsV2<'_>,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        self.validate_codec_runtime_source_with_work_v1(body, owner)?;
        self.types.with_checked_metadata(
            owner,
            |request, closure, layouts, k| {
                let inputs = SemanticInputs {
                    facts: *self.context.facts,
                    view: Metadata {
                        request,
                        declarations: &closure.declarations,
                        definitions: &closure.definitions,
                        type_map: &closure.type_map,
                        layouts,
                        origins: Origins::new(&request.origins),
                    },
                    final_input: None,
                };
                super::super::super::codec_runtime::with_direct(body, k, |direct, k| {
                    self.hasher_representations(direct.representations, k)?;
                    super::super::super::generated_body::validate_pre(
                        direct,
                        self.plan.get(),
                        &inputs,
                        k,
                    )
                })
            },
            error::rejected,
        )
    }
    /// Encode original V2 family facts including the independently captured ABI.
    /// Complete definition, emission and loaded-code admission remains required.
    pub fn original_codec_family_key_with_work_v2(
        &self,
        body: &GeneratedBodyPreInputsV2<'_>,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<Vec<u8>, SourceTypeRenderErrorV1> {
        self.validate_codec_runtime_source_with_work_v1(body, owner)?;
        owner.with_wire(
            self.context.request,
            |k| {
                super::super::super::codec_runtime::original_family_key_v2(
                    body,
                    self.context.binding,
                    k,
                )
            },
            error::rejected,
        )
    }
    /// Encode seven exact V2 source identities and selected runtime associations.
    /// Candidate and loaded-code membership are checked separately.
    pub fn original_codec_keys_with_work_v2(
        &self,
        body: &GeneratedBodyPreInputsV2<'_>,
        request_index: usize,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<[Vec<u8>; 7], SourceTypeRenderErrorV1> {
        self.validate_codec_runtime_source_with_work_v1(body, owner)?;
        owner.with_wire(
            self.context.request,
            |k| {
                let selected = self
                    .context
                    .request
                    .codecs
                    .get(request_index)
                    .ok_or(R::MissingReference)?;
                let index = u32::try_from(request_index).map_err(|_| R::Limit)?;
                super::super::super::codec_runtime::original_keys_v2(body, selected, index, k)
            },
            error::rejected,
        )
    }
    /// Check source/ABI associations against supplied independently selected requirements.
    /// The caller must join those requirements to the original checked source; this is not
    /// complete V2 preparation or proof of emitted imports or loaded code.
    pub fn validate_codec_runtime_source_with_work_v1(
        &self,
        body: &GeneratedBodyPreInputsV2<'_>,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        owner.check_identity(&self.identity)?;
        self.types.with_checked_metadata(
            owner,
            |request, closure, layouts, k| {
                let inputs = SemanticInputs {
                    facts: *self.context.facts,
                    view: Metadata {
                        request,
                        declarations: &closure.declarations,
                        definitions: &closure.definitions,
                        type_map: &closure.type_map,
                        layouts,
                        origins: Origins::new(&request.origins),
                    },
                    final_input: None,
                };
                source_abi(body, &inputs, self.context.binding, k)?;
                super::super::super::codec_runtime::codec_definitions(body, &inputs, k)?;
                let direct = super::super::super::codec_runtime::approved_direct(body, &inputs, k)?;
                self.hasher_representations(&direct, k)?;
                Ok(())
            },
            error::rejected,
        )
    }
    /// Check the independently selected ABI's closed descriptor shape under the original Work.
    /// This does not admit source associations, emitted imports, or loaded code.
    pub fn validate_codec_runtime_descriptor_with_work_v1(
        &self,
        abi: &CodecRuntimeAbiV1,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        owner.check_identity(&self.identity)?;
        owner.with_wire(
            self.context.request,
            |k| {
                crate::semantic::target_resource::validate_codec_runtime_descriptor(
                    abi,
                    self.context.facts.package,
                    k,
                )
                .map_err(TargetBindingReadErrorV1::from)
            },
            error::rejected,
        )
    }
    /// Encode the exact selected ABI descriptor under the same original Work.
    /// This key is an equality input only; source and emitted associations still require admission.
    pub fn codec_runtime_descriptor_key_with_work_v1(
        &self,
        abi: &CodecRuntimeAbiV1,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<Vec<u8>, SourceTypeRenderErrorV1> {
        owner.check_identity(&self.identity)?;
        owner.with_wire(
            self.context.request,
            |k| {
                crate::semantic::target_resource::validate_codec_runtime_descriptor(
                    abi,
                    self.context.facts.package,
                    k,
                )?;
                crate::semantic::target_resource::validate_codec_receipt_binding(
                    abi,
                    self.context.binding,
                    k,
                )?;
                k.key(abi).map_err(TargetBindingReadErrorV1::from)
            },
            error::rejected,
        )
    }
    /// Canonical original family binding and ordered representation requirements.
    pub fn original_codec_family_key_with_work_v1(
        &self,
        body: &GeneratedBodyPreInputsV1<'_>,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<Vec<u8>, SourceTypeRenderErrorV1> {
        self.validate_generated_pre_inputs_with_work_v1(body, owner)?;
        owner.with_wire(
            self.context.request,
            |k| generated_body::original_codec_family_key(body, self.context.binding, k),
            error::rejected,
        )
    }
    /// Encode the seven original selected Codec requirements with the original Work.
    /// These deterministic bytes identify requirements, not emitted or loaded code.
    pub fn original_codec_keys_with_work_v1(
        &self,
        body: &GeneratedBodyPreInputsV1<'_>,
        request_index: usize,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<[Vec<u8>; 7], SourceTypeRenderErrorV1> {
        self.validate_generated_pre_inputs_with_work_v1(body, owner)?;
        owner.with_wire(
            self.context.request,
            |k| {
                let selected = self
                    .context
                    .request
                    .codecs
                    .get(request_index)
                    .ok_or(R::MissingReference)?;
                let index = u32::try_from(request_index).map_err(|_| R::Limit)?;
                generated_body::original_codec_keys(body, selected, index, k)
            },
            error::rejected,
        )
    }
    /// Rejoin actual finalized Codec links to independently selected body requirements.
    /// This validates metadata and spans, not loaded-code residency or Source authority.
    pub fn validate_original_codec_links_with_work_v1<'s>(
        &self,
        body: &GeneratedBodyPreInputsV1<'_>,
        request_index: usize,
        finalized: &'s FinalizedTargetBoundTypesV1,
        assembly: &PreparedTargetTypesV1,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<&'s TargetBoundTypesV1, SourceTypeRenderErrorV1> {
        self.validate_generated_pre_inputs_with_work_v1(body, owner)?;
        let actual = finalized.read_with_work(assembly, owner)?;
        owner.with_wire(
            self.context.request,
            |k| {
                let selected = self
                    .context
                    .request
                    .codecs
                    .get(request_index)
                    .ok_or(R::MissingReference)?;
                generated_body::verify_original_codec_links(body, actual.body_links(), selected, k)
            },
            error::rejected,
        )?;
        Ok(actual)
    }
}

/// Validate the captured ABI without claiming that a source body is a native factory.
pub(in crate::semantic::target_binding_plan) fn source_abi(
    body: &GeneratedBodyPreInputsV2<'_>,
    inputs: &SemanticInputs<'_>,
    binding: &TargetRequestBindingV1,
    k: &mut crate::semantic::target_resource::wire::closed_wire::Kernel<'_, '_>,
) -> Result<(), TargetBindingReadErrorV1> {
    crate::semantic::target_resource::validate_codec_runtime_descriptor(
        body.codec_runtime,
        inputs.package,
        k,
    )?;
    crate::semantic::target_resource::validate_codec_receipt_binding(
        body.codec_runtime,
        binding,
        k,
    )?;
    let capability = body.profile.factory_link.ok_or(R::HelperMismatch)?;
    if body.profile.mode != GeneratedBodyProfileModeV1::ExecutableFactory
        || !k.equal(&capability.contract, body.profile.contract)?
        || !k.equal(body.profile.profile, &body.codec_runtime.profile)?
        || !k.equal(body.profile.contract, &body.codec_runtime.factory_link)?
    {
        return Err(R::HelperMismatch.into());
    }
    k.order(body.contracts, |contract| &contract.id)?;
    for contract in body.contracts {
        let frozen = k
            .find(
                &inputs.view.request.helper_contracts,
                &contract.id,
                |item| &item.id,
            )?
            .ok_or(R::MissingReference)?;
        if !k.equal(contract, frozen)? {
            return Err(R::HelperMismatch.into());
        }
    }
    super::super::super::codec_runtime::source_associations(
        body.codec_runtime,
        inputs.view.request,
        body.requirements,
        body.contracts,
        k,
    )?;
    Ok(())
}
