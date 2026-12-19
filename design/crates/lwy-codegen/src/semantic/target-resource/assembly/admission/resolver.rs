//! Immutable fresh-reader owner; no source or factory capability can be reconstructed.
use super::super::super::{
    wire::codec::wire_write,
    wire::{Cleanup, Wire},
    *,
};
use crate::semantic::render_control::*;
use crate::semantic::{
    codec_plan::*, graph::*, range_protocol::*, request::*, symbol::*, target_types::*,
};
use std::collections::BTreeMap;
struct Continue;
impl RenderControlProbeV1 for Continue {
    fn poll(&self) -> RenderControlStateV1 {
        RenderControlStateV1::Continue
    }
}
/// Owned, fully admitted structural metadata. All accessors borrow this owner.
pub struct ResolvedTargetTypeResourceV1 {
    pub(in crate::semantic::target_resource) data: Option<TargetTypeResourceV1>,
    pub(in crate::semantic::target_resource) range: Option<RangeModuleApiV1>,
    pub(in crate::semantic::target_resource) graph: BTreeMap<TypeId, usize>,
    pub(in crate::semantic::target_resource) references:
        super::super::super::model::key_index::KeyIndex<DefinitionIdV1>,
    pub(in crate::semantic::target_resource) binding_key: Vec<u8>,
    pub(in crate::semantic::target_resource) limits: RenderLimits,
    pub(in crate::semantic::target_resource) cleanup: Cleanup,
}
impl ResolvedTargetTypeResourceV1 {
    fn data(&self) -> &TargetTypeResourceV1 {
        // The option is taken only during Drop, after the last public borrow ends.
        self.data.as_ref().expect("live admitted resource owner")
    }
    /// Borrow already-admitted immutable DTOs for metered semantic composition.
    /// No lookup, cloning, fresh work owner or source capability is created here.
    pub(in crate::semantic) fn admitted_data(&self) -> &TargetTypeResourceV1 {
        self.data()
    }
    fn key<T: Wire>(&self, value: &T) -> Result<Vec<u8>, TargetResourceReadErrorV1> {
        let probe = Continue;
        let mut work = RenderWorkV1::new(
            SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: 256,
            },
            self.limits.steps,
        )
        .map_err(|_| TargetResourceReadErrorV1::Limit)?;
        wire_write::encode(value, self.limits.artifact_bytes, &mut work)
    }
    /// Exact admitted request binding; this is metadata, never live source proof.
    pub fn binding(&self) -> &TargetRequestBindingV1 {
        &self.data().binding
    }
    /// Resolve a complete declaration identity, including generic metadata and bounds.
    pub fn declaration(
        &self,
        symbol: &RenderSymbolId,
    ) -> Result<&DeclarationBindingV1, TargetResourceReadErrorV1> {
        let key = self.key(symbol)?;
        for declaration in &self.data().declarations {
            if self.key(&declaration.symbol)? == key {
                return Ok(declaration);
            }
        }
        Err(TargetResourceReadErrorV1::MissingReference)
    }
    /// Resolve a named alias while retaining its original underlying request TypeId.
    pub fn alias(
        &self,
        symbol: &RenderSymbolId,
    ) -> Result<&AliasSymbol, TargetResourceReadErrorV1> {
        let key = self.key(symbol)?;
        for alias in &self.data().alias_symbols {
            if self.key(&alias.symbol)? == key {
                return Ok(alias);
            }
        }
        Err(TargetResourceReadErrorV1::MissingReference)
    }
    /// Resolve one concrete graph/library reference through the admitted tables.
    pub fn resolve(
        &self,
        reference: &TargetTypeRefV1,
    ) -> Result<DefinitionIdV1, TargetResourceReadErrorV1> {
        let probe = Continue;
        let mut work = RenderWorkV1::new(
            SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: 256,
            },
            self.limits.steps,
        )
        .map_err(|_| TargetResourceReadErrorV1::Limit)?;
        let key = wire_write::encode(reference, self.limits.artifact_bytes, &mut work)?;
        self.references
            .get(&key, &mut work)?
            .copied()
            .ok_or(TargetResourceReadErrorV1::MissingReference)
    }
    /// Borrow the complete dense request/support definition.
    pub fn definition(
        &self,
        id: DefinitionIdV1,
    ) -> Result<&DefinitionV1, TargetResourceReadErrorV1> {
        self.data()
            .definitions
            .get(id.0 as usize)
            .ok_or(TargetResourceReadErrorV1::MissingReference)
    }
    /// Resolve an original TypeId only in its own carried request.
    pub fn graph_node(&self, id: TypeId) -> Result<&TypeNode, TargetResourceReadErrorV1> {
        self.graph
            .get(&id)
            .and_then(|index| self.data().request.graph.nodes.get(*index))
            .ok_or(TargetResourceReadErrorV1::MissingReference)
    }
    /// Resolve a complete request-bound operation key, including its codec identity.
    pub fn operation(
        &self,
        binding: &TargetRequestBindingV1,
        ty: TypeId,
        role: ValueOperationRoleV1,
        member: Option<String>,
        codec: Option<CodecIdentity>,
    ) -> Result<&TypeOperationV1, TargetResourceReadErrorV1> {
        let key = self.key(binding).map_err(|error| {
            if error == TargetResourceReadErrorV1::Limit {
                error
            } else {
                TargetResourceReadErrorV1::RequestMismatch
            }
        })?;
        if key != self.binding_key {
            return Err(TargetResourceReadErrorV1::RequestMismatch);
        }
        for link in &self.data().operation_links {
            let operation = &self.data().api.operations[link.operation as usize];
            if operation.type_id == ty
                && operation.role == role
                && operation.member == member
                && link.codec_identity == codec
            {
                return Ok(operation);
            }
        }
        Err(TargetResourceReadErrorV1::MissingReference)
    }
    /// Borrow the actual returned frame symbols.
    pub fn frame(
        &self,
        symbol: &RenderSymbolId,
    ) -> Result<&FrameSymbolsV1, TargetResourceReadErrorV1> {
        let key = self.key(symbol)?;
        for frame in &self.data().api.frames {
            if self.key(&frame.symbol)? == key {
                return Ok(frame);
            }
        }
        Err(TargetResourceReadErrorV1::MissingReference)
    }
    /// Borrow the exact concrete frame layout.
    pub fn layout(
        &self,
        symbol: &RenderSymbolId,
    ) -> Result<&FrameLayoutV1, TargetResourceReadErrorV1> {
        let key = self.key(symbol)?;
        for layout in &self.data().layouts {
            if self.key(&layout.symbol)? == key {
                return Ok(layout);
            }
        }
        Err(TargetResourceReadErrorV1::MissingReference)
    }
    /// Borrow an actual validated declaration span.
    pub fn symbol(
        &self,
        symbol: &EmittedSymbol,
    ) -> Result<&SymbolBindingV1, TargetResourceReadErrorV1> {
        self.data()
            .symbol_bindings
            .iter()
            .find(|binding| &binding.target == symbol)
            .ok_or(TargetResourceReadErrorV1::MissingReference)
    }
    /// Borrow integrity metadata for an explicit finite bundle artifact.
    pub fn artifact(&self, path: &str) -> Result<&ArtifactRefV1, TargetResourceReadErrorV1> {
        self.data()
            .artifacts
            .iter()
            .find(|artifact| artifact.path == path)
            .ok_or(TargetResourceReadErrorV1::MissingReference)
    }
    /// Borrow an exact admitted public helper import.
    pub fn helper(&self, key: &HelperKeyV1) -> Result<&HelperImportV1, TargetResourceReadErrorV1> {
        self.data()
            .helper_imports
            .iter()
            .find(|import| &import.key == key)
            .ok_or(TargetResourceReadErrorV1::MissingReference)
    }
    /// Borrow a complete plan by its original request codec index.
    pub fn codec(&self, index: u32) -> Result<&CodecProjectionV1, TargetResourceReadErrorV1> {
        self.data()
            .codec_projections
            .iter()
            .find(|codec| codec.request_index == index)
            .ok_or(TargetResourceReadErrorV1::MissingReference)
    }
    /// Borrow the unchanged admitted Range companion, when selected.
    pub fn range_api(&self) -> Option<&RangeModuleApiV1> {
        self.range.as_ref()
    }
}
impl Drop for ResolvedTargetTypeResourceV1 {
    fn drop(&mut self) {
        if let Some(data) = self.data.take() {
            data.discard(&mut self.cleanup);
        }
    }
}
