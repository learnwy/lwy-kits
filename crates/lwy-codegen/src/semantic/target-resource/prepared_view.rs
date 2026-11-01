//! Request/support preparation without any emitted API, artifact or fake reader.
use super::{
    kernel::Kernel,
    wire::{Cleanup, Wire},
    *,
};
use crate::semantic::{graph::*, render_control::*, request::*, target_types::*, validate::*};
use TargetResourceReadErrorV1 as E;
use std::collections::BTreeMap;

/// Private indexed pre-emission definitions, valid only with their original work owner.
pub struct PreparedTargetTypeViewV1 {
    request: Option<TypeEmissionRequest>,
    closure: Option<TargetDefinitionClosureV1>,
    layouts: Vec<FrameLayoutV1>,
    references: super::key_index::KeyIndex<DefinitionIdV1>,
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
            super::checked_graph::CheckedTargetGraphV1<'s>,
            &mut Kernel<'_, '_>,
        ) -> Result<T, X>,
        rejected: impl FnOnce(X) -> RenderRejected,
    ) -> Result<T, SourceTypeRenderErrorV1> {
        self.with_checked_metadata(
            owner,
            |request, _, layouts, k| {
                run(
                    super::checked_graph::CheckedTargetGraphV1::new(request, layouts),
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
            super::source::mapped,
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
                super::declarations::find(
                    &self.closure.as_ref().ok_or(E::Encoding)?.declarations,
                    symbol,
                    k,
                )
            },
            super::source::mapped,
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
            super::source::mapped,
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
        super::source::mapped,
    )
}
fn prepare(
    request: &TypeEmissionRequest,
    options: &TargetTypeAssemblyOptionsV1<'_>,
    validation: &RenderValidationContext,
    identity: WorkIdentity,
    k: &mut Kernel<'_, '_>,
) -> Result<PreparedTargetTypeViewV1, E> {
    super::provenance::range_request_bounds(request, k)?;
    super::provenance::request(request, k)?;
    if !k.equal(&request.graph.semantics, &validation.semantics)?
        || !k.equal(&options.binding.semantics, &request.graph.semantics)?
        || !k.equal(
            &options.binding.profile,
            &options.structural.package.profile.revision,
        )?
    {
        return Err(E::RequestMismatch);
    }
    let admitted = super::internal_hasher::admit(
        request,
        &options.resource_inputs.declarations,
        options.binding,
        Some(&options.structural.package.profile),
        options.internal_hasher,
        Some(options.structural),
        k,
    )?;
    for body in &admitted.bodies {
        if let DefinitionBodyV1::InternalHasherBorrow {
            reference: TargetTypeRefV1::Library { declaration, .. },
            ..
        } = body
        {
            for support in &options.resource_inputs.support_types {
                super::internal_hasher::reject_symbols(support, declaration, k)?;
            }
        }
    }
    let capacity = k
        .key(request)?
        .len()
        .checked_add(k.key(options.resource_inputs)?.len())
        .and_then(|n| n.checked_mul(2))
        .ok_or(E::Limit)?;
    let capacity = capacity
        .checked_add(
            k.key(&options.structural.layouts)?
                .len()
                .checked_mul(2)
                .ok_or(E::Limit)?,
        )
        .ok_or(E::Limit)?;
    let mut capacity = capacity;
    for body in &admitted.bodies {
        capacity = capacity
            .checked_add(k.key(body)?.len().checked_mul(2).ok_or(E::Limit)?)
            .ok_or(E::Limit)?;
    }
    #[cfg(test)]
    super::preparation_observer::attempting(k.work.performed(), capacity);
    k.work.admit_items(capacity as u64).map_err(|_| E::Limit)?;
    let mut result = PreparedTargetTypeViewV1 {
        request: None,
        closure: None,
        layouts: Vec::new(),
        references: super::key_index::KeyIndex::empty(),
        identity,
        cleanup: Cleanup::new(capacity)?,
    };
    #[cfg(test)]
    super::preparation_observer::reserved();
    result.request = Some(k.copy(request)?);
    #[cfg(test)]
    super::preparation_observer::adopted();
    let request = result.request.as_mut().ok_or(E::Encoding)?;
    // Definition IDs use numeric original-TypeId order, never decimal Wire-key order.
    // The borrowed request was already checked for duplicate IDs before copying.
    for index in 1..request.graph.nodes.len() {
        let mut at = index;
        while at > 0 {
            k.unit()?;
            if request.graph.nodes[at - 1].id < request.graph.nodes[at].id {
                break;
            }
            request.graph.nodes.swap(at - 1, at);
            at -= 1;
        }
    }
    result.closure = Some(super::build::build_admitted(
        request,
        None,
        options.resource_inputs,
        &admitted.bodies,
        k,
    )?);
    #[cfg(test)]
    super::preparation_observer::adopted();
    let closure = result.closure.as_ref().ok_or(E::Encoding)?;
    super::definitions::validate_core(
        &super::definitions::DefinitionInputs {
            request,
            declarations: &closure.declarations,
            definitions: &closure.definitions,
            type_map: &closure.type_map,
        },
        &mut BTreeMap::new(),
        &mut result.references,
        k,
    )?;
    super::preparation_checks::validate(
        request,
        options,
        validation,
        closure,
        &result.references,
        k,
    )?;
    result.layouts = k.copy(&options.structural.layouts)?;
    Ok(result)
}
