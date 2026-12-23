//! Closed construction of projection metadata from the retained checked closure.
use super::*;
#[cfg(feature = "semantic-cpp")]
use crate::semantic::range_protocol::RangeProtocolBindingV1;
use std::rc::Rc;

/// Identity of one live prepared metadata capture, independent of plan-file provenance.
#[derive(Clone)]
pub(in crate::semantic::target_resource) struct ProjectionMetadataOrigin(Rc<()>);

impl ProjectionMetadataOrigin {
    pub(in crate::semantic::target_resource) fn same(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

/// The exact prepared source tables used by a binding catalogue.
#[derive(Clone, Copy)]
pub(in crate::semantic) struct PreparedProjectionSource<'a> {
    request: &'a TypeEmissionRequest,
    origins: &'a OriginTable,
    declarations: &'a [DeclarationBindingV1],
    metadata: &'a ProjectionMetadataOrigin,
}

impl<'a> PreparedProjectionSource<'a> {
    pub(in crate::semantic::target_resource) fn admit(
        self,
        request: &TypeEmissionRequest,
        metadata: &ProjectionMetadataOrigin,
        resource: &'a ResolvedTargetTypeResourceV1,
    ) -> Option<AdmittedProjectionSource<'a>> {
        if !std::ptr::eq(self.request, request) || !self.metadata.same(metadata) {
            return None;
        }
        Some(AdmittedProjectionSource {
            source: self,
            resource,
        })
    }
}

/// The source tables and the independently admitted resource in one live view.
pub(in crate::semantic) struct AdmittedProjectionSource<'a> {
    source: PreparedProjectionSource<'a>,
    resource: &'a ResolvedTargetTypeResourceV1,
}

impl AdmittedProjectionSource<'_> {
    pub(in crate::semantic) fn matches(
        &self,
        source: PreparedProjectionSource<'_>,
        resource: &ResolvedTargetTypeResourceV1,
    ) -> bool {
        std::ptr::eq(self.source.request, source.request)
            && std::ptr::eq(self.source.origins, source.origins)
            && std::ptr::eq(self.source.declarations, source.declarations)
            && self.source.metadata.same(source.metadata)
            && std::ptr::eq(self.resource, resource)
    }
}

/// C++ writer records and Range rows supplied independently of the checked closure.
#[cfg(feature = "semantic-cpp")]
pub(in crate::semantic) struct PreparedProjectionParts {
    pub operation_links: Vec<OperationLinkV1>,
    pub symbol_bindings: Vec<SymbolBindingV1>,
    pub codec_projections: Vec<CodecProjectionV1>,
    pub range_bindings: Vec<RangeProtocolBindingV1>,
}

/// Immutable projection constructed from retained checked metadata and real output records.
pub struct PreparedTargetProjectionV1 {
    projection: TargetResourceProjectionV1,
    metadata: ProjectionMetadataOrigin,
}

impl PreparedTargetProjectionV1 {
    /// Borrow the exact projected resource fields for assembly.
    pub fn projection(&self) -> &TargetResourceProjectionV1 {
        &self.projection
    }

    pub(in crate::semantic::target_resource) fn metadata(&self) -> &ProjectionMetadataOrigin {
        &self.metadata
    }
}

impl PreparedTargetTypeInputsV1<'_> {
    /// Bind only the actual tables borrowed from this checked preparation.
    pub(in crate::semantic) fn projection_source(
        &self,
        request: &TypeEmissionRequest,
        origins: &OriginTable,
        declarations: &[DeclarationBindingV1],
    ) -> Option<PreparedProjectionSource<'_>> {
        let checked = self.view.request.as_ref()?;
        let closure = self.view.closure.as_ref()?;
        if !std::ptr::eq(checked, request)
            || !std::ptr::eq(&checked.origins, origins)
            || !std::ptr::eq(closure.declarations.as_slice(), declarations)
        {
            return None;
        }
        Some(PreparedProjectionSource {
            request: self.request,
            origins: &checked.origins,
            declarations: &closure.declarations,
            metadata: self.projection_metadata.as_ref()?,
        })
    }

    #[cfg(feature = "semantic-cpp")]
    pub(in crate::semantic) fn capture_projection_with_work(
        &mut self,
        parts: PreparedProjectionParts,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<PreparedTargetProjectionV1, SourceTypeRenderErrorV1> {
        self.check_work(owner)?;
        let (projection, metadata) = owner.with_wire(
            owner.request(),
            |k| {
                k.admit_items(1)?;
                k.unit()?;
                let projection = self.copy_projection_metadata(parts, k)?;
                Ok((projection, ProjectionMetadataOrigin(Rc::new(()))))
            },
            super::super::super::assembly::admission::source::mapped,
        )?;
        self.projection_metadata = Some(metadata.clone());
        Ok(PreparedTargetProjectionV1 {
            projection,
            metadata,
        })
    }

    #[cfg(feature = "semantic-cpp")]
    fn copy_projection_metadata(
        &self,
        parts: PreparedProjectionParts,
        k: &mut Kernel<'_, '_>,
    ) -> Result<TargetResourceProjectionV1, E> {
        let closure = self.view.closure.as_ref().ok_or(E::Encoding)?;
        Ok(TargetResourceProjectionV1 {
            binding: k.copy(self.options.binding)?,
            declarations: k.copy(&closure.declarations)?,
            definitions: k.copy(&closure.definitions)?,
            type_map: k.copy(&closure.type_map)?,
            layouts: k.copy(&self.options.structural.layouts)?,
            operation_links: parts.operation_links,
            symbol_bindings: parts.symbol_bindings,
            helper_imports: vec![],
            codec_projections: parts.codec_projections,
            range_bindings: parts.range_bindings,
            range_companion: None,
        })
    }
}
