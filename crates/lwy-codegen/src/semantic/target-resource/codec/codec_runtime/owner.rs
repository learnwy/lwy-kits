//! A copied Codec payload owns its iterative cleanup independently of the base reader.
use super::*;
use crate::semantic::target_resource::{wire::closed_wire::*, kernel::Kernel};
pub(in crate::semantic::target_resource) struct CodecPayload {
    value: Option<CodecRuntimeResourceV1>,
    cleanup: Cleanup,
}
impl CodecPayload {
    pub(super) fn adopt(value: CodecRuntimeResourceV1, cleanup: Cleanup) -> Self {
        Self {
            value: Some(value),
            cleanup,
        }
    }

    pub(in crate::semantic::target_resource) fn copy(
        value: &CodecRuntimeResourceV1,
        k: &mut Kernel<'_, '_>,
    ) -> Result<Self, TargetResourceReadErrorV1> {
        let (value, cleanup) = k.materialize_with_cleanup(value)?;
        Ok(Self {
            value: Some(value),
            cleanup,
        })
    }
    pub(in crate::semantic::target_resource) fn get(&self) -> &CodecRuntimeResourceV1 {
        self.value.as_ref().expect("live Codec resource payload")
    }
}
impl Drop for CodecPayload {
    fn drop(&mut self) {
        if let Some(value) = self.value.take() {
            value.discard(&mut self.cleanup);
        }
    }
}
