//! Codec assembly borrows the same original structural and source owner.
use super::*;
impl PreparedTargetTypesV1 {
    /// Original-work guarded access to the admitted minor-3 Codec payload.
    pub fn codec_runtime_with_work<'s>(
        &'s self,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<Option<&'s CodecRuntimeResourceV1>, SourceTypeRenderErrorV1> {
        owner.check_identity(&self.identity)?;
        owner.poll()?;
        Ok(self.codec_runtime.as_ref().map(|payload| payload.get()))
    }
}
/// Retain and read back the actual minor-3 output with its independent original ABI.
// Remove when an accepted compatible or versioned request contract reduces this public entry's arity.
#[expect(
    clippy::too_many_arguments,
    reason = "The public V2 signature retains independent inputs and original Work."
)]
pub fn prepare_target_types_codec_with_work_v2(
    request: &TypeEmissionRequest,
    types: &TargetTypesV1,
    projection: &TargetResourceProjectionV1,
    options: &TargetTypeAssemblyOptionsV1<'_>,
    validation: &RenderValidationContext,
    codec: &CodecRuntimeResourceV1,
    expected_abi: &CodecRuntimeAbiV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<PreparedTargetTypesV1, SourceTypeRenderErrorV1> {
    prepare_types(
        request,
        super::super::super::assembly::assembly_candidate::AssemblyCandidate::Borrowed(types),
        projection,
        options,
        validation,
        AssemblyChecks::Fresh(Some((codec, expected_abi))),
        owner,
    )
}
