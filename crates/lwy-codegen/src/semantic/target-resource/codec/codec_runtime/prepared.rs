//! Provisional payload ownership preserves the original Work and iterative cleanup.
use super::*;
use crate::semantic::render_control::SourceTypeRenderErrorV1;
use crate::semantic::target_resource::{wire::codec::wire_write, WorkIdentity};

/// Provisional original ABI joined to actual typed-emitter associations.
/// This is metadata and does not establish loaded-code membership.
pub struct PreparedCodecRuntimeResourceV1 {
    payload: super::owner::CodecPayload,
    identity: WorkIdentity,
}
impl PreparedCodecRuntimeResourceV1 {
    /// Borrow under the exact original attempt.
    pub fn read_with_work<'s>(
        &'s self,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<&'s CodecRuntimeResourceV1, SourceTypeRenderErrorV1> {
        owner.check_identity(&self.identity)?;
        owner.poll()?;
        Ok(self.payload.get())
    }
}
/// Retain finite emitter associations and the independent original ABI under one attempt.
/// Full resource, definition and code admission must still follow.
pub fn prepare_codec_runtime_resource_with_work_v1(
    abi: &CodecRuntimeAbiV1,
    symbols: &Vec<CodecRuntimeSymbolBindingV1>,
    imports: &Vec<CodecRuntimeImportV1>,
    static_helpers: &Vec<HelperKeyV1>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<PreparedCodecRuntimeResourceV1, SourceTypeRenderErrorV1> {
    let identity = owner.bind_identity()?;
    let request = owner.request();
    owner.with_wire(
        request,
        |k| {
            let bytes = wire_write::encode_record(
                &[
                    ("abi", abi),
                    ("symbols", symbols),
                    ("imports", imports),
                    ("static_helpers", static_helpers),
                ],
                k.byte_limit(),
                k.work,
            )?;
            let (value, cleanup) = k.decode_with_cleanup::<CodecRuntimeResourceV1>(&bytes)?;
            let payload = super::owner::CodecPayload::adopt(value, cleanup);
            Ok(PreparedCodecRuntimeResourceV1 { payload, identity })
        },
        super::super::super::assembly::admission::source::mapped,
    )
}
