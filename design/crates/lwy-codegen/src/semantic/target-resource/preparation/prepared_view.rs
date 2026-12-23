//! Request/support preparation without any emitted API, artifact or fake reader.
use super::super::{
    kernel::Kernel,
    wire::{Cleanup, Wire},
    *,
};
use crate::semantic::{graph::*, render_control::*, request::*, target_types::*, validate::*};
use TargetResourceReadErrorV1 as E;
use std::collections::BTreeMap;

mod projection;
#[cfg(feature = "semantic-cpp")]
pub(in crate::semantic) use projection::PreparedProjectionParts;
pub use projection::PreparedTargetProjectionV1;
pub(in crate::semantic::target_resource) use projection::ProjectionMetadataOrigin;
pub(in crate::semantic) use projection::{AdmittedProjectionSource, PreparedProjectionSource};

/// Private indexed pre-emission definitions, valid only with their original work owner.
pub struct PreparedTargetTypeViewV1 {
    request: Option<TypeEmissionRequest>,
    closure: Option<TargetDefinitionClosureV1>,
    layouts: Vec<FrameLayoutV1>,
    references: super::super::model::key_index::KeyIndex<DefinitionIdV1>,
    identity: WorkIdentity,
    cleanup: Cleanup,
}
impl Drop for PreparedTargetTypeViewV1 {
    fn drop(&mut self) {
        std::mem::take(&mut self.layouts).discard(&mut self.cleanup);
        if let Some(request) = self.request.take() {
            request.discard(&mut self.cleanup);
        }
        if let Some(closure) = self.closure.take() {
            closure.declarations.discard(&mut self.cleanup);
            closure.definitions.discard(&mut self.cleanup);
        }
    }
}
impl PreparedTargetTypeViewV1 {
    /// Lend the same graph interface used by ordinary structural transforms.
    pub(in crate::semantic) fn with_checked_graph<'s, T, X: From<E>>(
        &'s self,
        owner: &mut SourceTargetWorkV1<'_, '_>,
        run: impl FnOnce(
            super::super::graph::checked_graph::CheckedTargetGraphV1<'s>,
            &mut Kernel<'_, '_>,
        ) -> Result<T, X>,
        rejected: impl FnOnce(X) -> RenderRejected,
    ) -> Result<T, SourceTypeRenderErrorV1> {
        self.with_checked_metadata(
            owner,
            |request, _, layouts, k| {
                run(
                    super::super::graph::checked_graph::CheckedTargetGraphV1::new(request, layouts),
                    k,
                )
            },
            rejected,
        )
    }
    /// Compose checked metadata with the original meter inside one semantic stage.
    /// Returned metadata borrows this preparation, never the mutable work owner.
    /// Consumers charge traversal/comparison through the supplied Kernel; no fresh
    /// resolver, mutable metadata, final admission or source capability is supplied.
    pub(in crate::semantic) fn with_checked_metadata<'s, T, X: From<E>>(
        &'s self,
        owner: &mut SourceTargetWorkV1<'_, '_>,
        run: impl FnOnce(
            &'s TypeEmissionRequest,
            &'s TargetDefinitionClosureV1,
            &'s [FrameLayoutV1],
            &mut Kernel<'_, '_>,
        ) -> Result<T, X>,
        rejected: impl FnOnce(X) -> RenderRejected,
    ) -> Result<T, SourceTypeRenderErrorV1> {
        owner.check_identity(&self.identity)?;
        let request = owner.request();
        owner.with_wire(
            request,
            |k| {
                run(
                    self.request.as_ref().ok_or(E::Encoding)?,
                    self.closure.as_ref().ok_or(E::Encoding)?,
                    &self.layouts,
                    k,
                )
            },
            rejected,
        )
    }
    /// Resolve an actual request or finite library reference under the original budget.
    pub fn definition_with_work<'s>(
        &'s self,
        reference: &TargetTypeRefV1,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<&'s DefinitionV1, SourceTypeRenderErrorV1> {
        owner.check_identity(&self.identity)?;
        let request = owner.request();
        owner.with_wire(
            request,
            |k| {
                let key = k.key(reference)?;
                let id = self
                    .references
                    .get(&key, k.work)?
                    .ok_or(E::MissingReference)?;
                self.closure
                    .as_ref()
                    .ok_or(E::Encoding)?
                    .definitions
                    .get(id.0 as usize)
                    .ok_or(E::MissingReference)
            },
            super::super::assembly::admission::source::mapped,
        )
    }
    /// Borrow a checked declaration and its real binders or signature.
    pub fn declaration_with_work<'s>(
        &'s self,
        symbol: &RenderSymbolId,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<&'s DeclarationBindingV1, SourceTypeRenderErrorV1> {
        owner.check_identity(&self.identity)?;
        let request = owner.request();
        owner.with_wire(
            request,
            |k| {
                super::super::graph::declarations::find(
                    &self.closure.as_ref().ok_or(E::Encoding)?.declarations,
                    symbol,
                    k,
                )
            },
            super::super::assembly::admission::source::mapped,
        )
    }
    /// Borrow a checked dense definition without replacing its original TypeId.
    pub fn definition_by_id_with_work<'s>(
        &'s self,
        id: DefinitionIdV1,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<&'s DefinitionV1, SourceTypeRenderErrorV1> {
        owner.check_identity(&self.identity)?;
        let request = owner.request();
        owner.with_wire(
            request,
            |k| {
                k.unit()?;
                self.closure
                    .as_ref()
                    .ok_or(E::Encoding)?
                    .definitions
                    .get(id.0 as usize)
                    .ok_or(E::MissingReference)
            },
            super::super::assembly::admission::source::mapped,
        )
    }
}
/// One checked pre-emission type view tied to the exact borrowed inputs and Work.
/// It may be reused within that attempt. Each emitted artifact still requires admission.
pub struct PreparedTargetTypeInputsV1<'a> {
    request: &'a TypeEmissionRequest,
    options: TargetTypeAssemblyOptionsV1<'a>,
    validation: &'a RenderValidationContext,
    view: PreparedTargetTypeViewV1,
    pub(in crate::semantic::target_resource) projection_metadata: Option<ProjectionMetadataOrigin>,
}
impl<'a> PreparedTargetTypeInputsV1<'a> {
    /// Check and retain the exact immutable request, structural options and validation.
    pub fn prepare_with_work_v1(
        request: &'a TypeEmissionRequest,
        options: &TargetTypeAssemblyOptionsV1<'a>,
        validation: &'a RenderValidationContext,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<Self, SourceTypeRenderErrorV1> {
        let view = prepare_target_type_view_with_work_v1(request, options, validation, owner)?;
        Ok(Self {
            request,
            options: TargetTypeAssemblyOptionsV1 {
                structural: options.structural,
                binding: options.binding,
                resource_inputs: options.resource_inputs,
                internal_hasher: options.internal_hasher,
            },
            validation,
            view,
            projection_metadata: None,
        })
    }

    pub(in crate::semantic) fn check_inputs(
        &self,
        request: &TypeEmissionRequest,
        options: &TargetTypeAssemblyOptionsV1<'_>,
        validation: &RenderValidationContext,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        self.check_work(owner)?;
        let same_hasher = match (self.options.internal_hasher, options.internal_hasher) {
            (None, None) => true,
            (Some(original), Some(other)) => std::ptr::eq(original, other),
            _ => false,
        };
        if !std::ptr::eq(self.request, request)
            || !std::ptr::eq(self.options.structural, options.structural)
            || !std::ptr::eq(self.options.binding, options.binding)
            || !std::ptr::eq(self.options.resource_inputs, options.resource_inputs)
            || !std::ptr::eq(self.validation, validation)
            || !same_hasher
        {
            return owner.reject(super::super::assembly::admission::source::mapped(
                E::RequestMismatch,
            ));
        }
        Ok(())
    }

    pub(in crate::semantic::target_resource) fn check_work(
        &self,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        owner.check(self.request, None)?;
        owner.check_identity(&self.view.identity)
    }

    pub(in crate::semantic) fn view(&self) -> &PreparedTargetTypeViewV1 {
        &self.view
    }

    /// Read the original closure after checking this actual emitted API against it.
    #[cfg(feature = "semantic-cpp")]
    pub(in crate::semantic) fn definition_closure_for_api_with_work<'s>(
        &'s self,
        api: &TargetTypeApiV1,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<&'s TargetDefinitionClosureV1, SourceTypeRenderErrorV1> {
        self.check_work(owner)?;
        owner.with_wire(
            self.request,
            |k| {
                let closure = self.view.closure.as_ref().ok_or(E::Encoding)?;
                super::super::assembly::build::validate_api_closure(
                    api,
                    self.options.resource_inputs,
                    &closure.definitions,
                    closure.type_map.len(),
                    &self.view.references,
                    k,
                )?;
                Ok(closure)
            },
            super::super::assembly::admission::source::mapped,
        )
    }

    /// Admit this candidate's real output using the retained pre-emission checks.
    pub fn assemble_with_work_v1(
        &self,
        types: &TargetTypesV1,
        projection: &TargetResourceProjectionV1,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<PreparedTargetTypesV1, SourceTypeRenderErrorV1> {
        self.check_work(owner)?;
        super::prepared_assembly::prepare_types(
            self.request,
            super::super::assembly::assembly_candidate::AssemblyCandidate::Borrowed(types),
            projection,
            &self.options,
            self.validation,
            super::prepared_assembly::AssemblyChecks::Prepared(&self.view),
            owner,
        )
    }
}
/// Semantic composition entry for binding preparation; no emitted result is needed.
/// The owner owns all copied metadata and must remain alive through emission.
/// Every lookup takes the same original work owner; final assembly still admits the API closure.
pub(in crate::semantic) fn prepare_target_type_view_with_work_v1(
    request: &TypeEmissionRequest,
    options: &TargetTypeAssemblyOptionsV1<'_>,
    validation: &RenderValidationContext,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<PreparedTargetTypeViewV1, SourceTypeRenderErrorV1> {
    owner.check(request, None)?;
    let identity = owner.bind_identity()?;
    owner.with_wire(
        request,
        |k| prepare(request, options, validation, identity, k),
        |(stage, error)| super::super::assembly::admission::source::mapped_at(error, stage),
    )
}
mod admission;
use admission::prepare;
