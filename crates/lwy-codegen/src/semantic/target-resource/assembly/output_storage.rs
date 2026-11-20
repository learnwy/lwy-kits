//! Private immutable target output and its one iterative cleanup owner.
use super::super::{
    TargetArtifactBytesV1, TargetResourceReadErrorV1 as E,
    kernel::Kernel,
    wire::{Cleanup, Wire},
};
use crate::semantic::target_types::TargetTypesV1;
use std::sync::Arc;

pub(in crate::semantic::target_resource) struct RetainedTypeOutput {
    types: Option<TargetTypesV1>,
    cleanup: Cleanup,
}
impl Drop for RetainedTypeOutput {
    fn drop(&mut self) {
        if let Some(types) = self.types.take() {
            types.api.discard(&mut self.cleanup);
        }
    }
}

/// A read-only reference to the exact prepared file and API allocation.
pub(in crate::semantic) struct SharedTypeOutput(Arc<RetainedTypeOutput>);
impl SharedTypeOutput {
    pub(in crate::semantic) fn types(&self) -> &TargetTypesV1 {
        self.0.types.as_ref().expect("live shared target output")
    }
}

// Remove when an existing funded owner can retain local output without allocation, or the local route retires.
#[expect(
    clippy::large_enum_variant,
    reason = "Inline local output returns without allocation and shared output keeps exact identity."
)]
pub(in crate::semantic::target_resource) enum TypeOutputStorage {
    Local(RetainedTypeOutput),
    Shared(SharedTypeOutput),
}
impl TypeOutputStorage {
    pub(in crate::semantic::target_resource) fn local(
        types: TargetTypesV1,
        cleanup: Cleanup,
    ) -> Self {
        Self::Local(RetainedTypeOutput {
            types: Some(types),
            cleanup,
        })
    }

    pub(in crate::semantic::target_resource) fn shared(
        types: TargetTypesV1,
        cleanup: Cleanup,
        k: &mut Kernel<'_, '_>,
    ) -> Result<Self, E> {
        let output = RetainedTypeOutput {
            types: Some(types),
            cleanup,
        };
        k.admit_items(1)?;
        k.unit()?;
        Ok(Self::Shared(SharedTypeOutput(Arc::new(output))))
    }

    pub(in crate::semantic::target_resource) fn types(&self) -> &TargetTypesV1 {
        match self {
            Self::Local(output) => output.types.as_ref().expect("live target output"),
            Self::Shared(output) => output.types(),
        }
    }

    pub(in crate::semantic::target_resource) fn share(
        &self,
        k: &mut Kernel<'_, '_>,
    ) -> Result<Option<SharedTypeOutput>, E> {
        match self {
            Self::Shared(output) => {
                k.unit()?;
                Ok(Some(SharedTypeOutput(Arc::clone(&output.0))))
            }
            Self::Local(_) => Ok(None),
        }
    }

    pub(in crate::semantic::target_resource) fn shares(&self, other: &SharedTypeOutput) -> bool {
        matches!(self, Self::Shared(output) if Arc::ptr_eq(&output.0, &other.0))
    }
}
impl TargetArtifactBytesV1 for TypeOutputStorage {
    fn get(&self, path: &str) -> Option<&[u8]> {
        self.types()
            .rendered
            .files
            .iter()
            .find(|file| file.path == path)
            .map(|file| file.bytes.as_slice())
    }
}
