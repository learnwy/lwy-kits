//! Provisional ownership of exact composed files and their typed API.
use super::super::wire::{Cleanup, Wire};
#[cfg(any(test, feature = "semantic-cpp"))]
use super::super::{TargetResourceReadErrorV1 as E, kernel::Kernel};
#[cfg(any(test, feature = "semantic-cpp"))]
use crate::semantic::symbol::RenderedTypes;
use crate::semantic::{
    symbol::ArtifactFile,
    target_types::{TargetTypeApiV1, TargetTypesV1},
};

use std::{any::Any, sync::Arc};

/// Identity and ownership of the exact immutable plan storage that emitted the file.
#[derive(Clone)]
pub(in crate::semantic) struct BindingPlanOrigin(Arc<dyn Any + Send + Sync>);
impl BindingPlanOrigin {
    pub(in crate::semantic) fn from_storage<T: Any + Send + Sync>(storage: Arc<T>) -> Self {
        Self(storage)
    }

    pub(in crate::semantic::target_resource) fn same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

#[cfg(feature = "semantic-cpp")]
pub(in crate::semantic) struct ComposedBindingArtifact {
    file: ArtifactFile,
    origin: Option<BindingPlanOrigin>,
}
#[cfg(feature = "semantic-cpp")]
impl ComposedBindingArtifact {
    pub(in crate::semantic) fn new(file: ArtifactFile, origin: Option<BindingPlanOrigin>) -> Self {
        Self { file, origin }
    }

    pub(in crate::semantic) fn file(&self) -> &ArtifactFile {
        &self.file
    }
}

/// One-use composed output with the iterative cleanup reserved by its API reader.
pub struct OwnedTargetTypesCandidateV1 {
    types: Option<TargetTypesV1>,
    cleanup: Cleanup,
    binding_plan: Option<BindingPlanOrigin>,
}
impl OwnedTargetTypesCandidateV1 {
    #[cfg(feature = "semantic-cpp")]
    pub(in crate::semantic) fn materialize(
        mut rendered: RenderedTypes,
        api: &TargetTypeApiV1,
        binding: Option<ComposedBindingArtifact>,
        k: &mut Kernel<'_, '_>,
    ) -> Result<Self, E> {
        let binding_plan = if let Some(ComposedBindingArtifact { file, origin }) = binding {
            // The composer reserved this last candidate slot before validation.
            k.unit()?;
            rendered.files.push(file);
            origin
        } else {
            None
        };
        let (api, cleanup) = k.materialize_with_cleanup(api)?;
        Ok(Self {
            types: Some(TargetTypesV1 { rendered, api }),
            cleanup,
            binding_plan,
        })
    }

    #[cfg(test)]
    pub(in crate::semantic::target_resource) fn materialize_rendered(
        rendered: RenderedTypes,
        api: &TargetTypeApiV1,
        k: &mut Kernel<'_, '_>,
    ) -> Result<Self, E> {
        let (api, cleanup) = k.materialize_with_cleanup(api)?;
        Ok(Self {
            types: Some(TargetTypesV1 { rendered, api }),
            cleanup,
            binding_plan: None,
        })
    }

    #[cfg(feature = "semantic-cpp")]
    pub(in crate::semantic) fn into_types(mut self) -> TargetTypesV1 {
        self.types.take().expect("live composed candidate")
    }

    fn types(&self) -> &TargetTypesV1 {
        self.types.as_ref().expect("live composed candidate")
    }

    pub(in crate::semantic::target_resource) fn take_files(&mut self) -> Vec<ArtifactFile> {
        std::mem::take(
            &mut self
                .types
                .as_mut()
                .expect("live composed candidate")
                .rendered
                .files,
        )
    }

    pub(in crate::semantic::target_resource) fn into_api(
        mut self,
    ) -> (TargetTypeApiV1, Cleanup, Option<BindingPlanOrigin>) {
        let TargetTypesV1 { api, rendered: _ } =
            self.types.take().expect("live composed candidate");
        (
            api,
            std::mem::replace(&mut self.cleanup, Cleanup::empty()),
            self.binding_plan.take(),
        )
    }
}
impl Drop for OwnedTargetTypesCandidateV1 {
    fn drop(&mut self) {
        if let Some(types) = self.types.take() {
            types.api.discard(&mut self.cleanup);
        }
    }
}

pub(in crate::semantic::target_resource) enum AssemblyCandidate<'a> {
    Borrowed(&'a TargetTypesV1),
    Owned(&'a mut Option<OwnedTargetTypesCandidateV1>),
}
impl AssemblyCandidate<'_> {
    pub(in crate::semantic::target_resource) fn types(&self) -> &TargetTypesV1 {
        match self {
            Self::Borrowed(types) => types,
            Self::Owned(candidate) => candidate.as_ref().expect("live assembly candidate").types(),
        }
    }
}
