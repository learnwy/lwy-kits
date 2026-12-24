//! Full supplied metadata checks before emitted API reachability exists.
use super::super::{kernel::Kernel, model::key_index::KeyIndex, wire::codec::wire_write, *};
use crate::semantic::{graph::*, request::*, target_types::*, validate::*};
use TargetResourceReadErrorV1 as E;
pub(in crate::semantic::target_resource) fn validate(
    request: &TypeEmissionRequest,
    options: &TargetTypeAssemblyOptionsV1<'_>,
    validation: &RenderValidationContext,
    closure: &TargetDefinitionClosureV1,
    references: &KeyIndex<DefinitionIdV1>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let declarations = &closure.declarations;
    let canonical = super::super::graph::declarations::validate_bodies(declarations, k)?;
    super::super::graph::declarations::native_exports(request, declarations, k)?;
    super::super::graph::declarations::validate_values_canonical(request, canonical.view(), k)?;
    super::super::graph::declarations::validate_values_canonical(
        options.resource_inputs,
        canonical.view(),
        k,
    )?;
    super::super::graph::declarations::validate_values_canonical(
        &options.structural.layouts,
        canonical.view(),
        k,
    )?;
    super::super::graph::provenance::provenance::values(options.resource_inputs, k)?;
    let origins = origin_index(request, k)?;
    for declaration in declarations {
        k.unit()?;
        indexed_origin(&origins, declaration.origin, k)?;
    }
    for contract in &request.helper_contracts {
        for symbol in &contract.symbols {
            k.unit()?;
            super::super::graph::declarations::helper_signature_canonical(
                &symbol.signature,
                canonical.view(),
                k,
            )?;
        }
    }
    let bytes = k.bytes;
    wire_write::visit(
        options.resource_inputs,
        bytes,
        k.work,
        &mut |value, work| {
            if let Some(reference) = value.as_any().downcast_ref::<TargetTypeRefV1>() {
                let mut k = Kernel { work, bytes };
                let key = k.key(reference)?;
                references.get(&key, k.work)?.ok_or(E::MissingReference)?;
            }
            Ok(())
        },
    )?;
    layouts(request, &options.structural.layouts, Some(declarations), k)?;
    graph_opaque(request, options.structural, validation, k)?;
    for definition in &closure.definitions {
        k.unit()?;
        if let DefinitionBodyV1::LibraryInstance {
            shape:
                ProjectedTypeShapeV1::LibraryOpaque {
                    identity,
                    role,
                    arguments,
                    representation_contract,
                },
            ..
        } = &definition.body
        {
            if !k.equal(arguments, &identity.type_arguments)? {
                return Err(E::RequestMismatch);
            }
            opaque(
                OpaqueShape {
                    declaration: &identity.declaration,
                    role: *role,
                    types: identity.type_arguments.len(),
                    consts: identity.const_arguments.len(),
                    representation: representation_contract,
                },
                options.structural,
                validation,
                k,
            )?;
        }
    }
    Ok(())
}
struct OpaqueShape<'a> {
    declaration: &'a RenderSymbolId,
    role: OpaqueRole,
    types: usize,
    consts: usize,
    representation: &'a Revision,
}
fn opaque(
    shape: OpaqueShape<'_>,
    options: &TargetRenderOptionsV1,
    validation: &RenderValidationContext,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let OpaqueShape {
        declaration,
        role,
        types,
        consts,
        representation,
    } = shape;
    let trusted = k
        .find(&validation.opaque_declarations, declaration, |item| {
            &item.declaration
        })?
        .ok_or(E::RequestMismatch)?;
    let selected = k
        .find(&options.opaque, declaration, |item| &item.declaration)?
        .ok_or(E::RequestMismatch)?;
    if trusted.role != role
        || selected.role != role
        || trusted.type_arity != types
        || trusted.const_arity != consts
        || selected.type_arity as usize != types
        || !k.equal(representation, &trusted.representation_contract)?
        || !k.equal(representation, &selected.representation)?
    {
        return Err(E::RequestMismatch);
    }
    Ok(())
}
fn origin_index(request: &TypeEmissionRequest, k: &mut Kernel<'_, '_>) -> Result<Vec<OriginId>, E> {
    k.admit_items(request.origins.entries.len() as u64)?;
    let mut ids = Vec::new();
    ids.try_reserve_exact(request.origins.entries.len())
        .map_err(|_| E::Limit)?;
    for entry in &request.origins.entries {
        k.unit()?;
        ids.push(entry.id);
    }
    k.sort(&mut ids, |id| id)?;
    Ok(ids)
}
fn indexed_origin(ids: &[OriginId], expected: OriginId, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    let expected = k.key(&expected)?;
    let mut low = 0;
    let mut high = ids.len();
    while low < high {
        k.unit()?;
        let middle = low + (high - low) / 2;
        let candidate = k.key(&ids[middle])?;
        match k.compare_bytes(&candidate, &expected)? {
            std::cmp::Ordering::Less => low = middle + 1,
            std::cmp::Ordering::Greater => high = middle,
            std::cmp::Ordering::Equal => return Ok(()),
        }
    }
    Err(E::MissingReference)
}
fn origin(request: &TypeEmissionRequest, id: OriginId, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    k.find(&request.origins.entries, &id, |entry| &entry.id)?
        .ok_or(E::MissingReference)?;
    Ok(())
}

pub(in crate::semantic::target_resource) fn layouts(
    request: &TypeEmissionRequest,
    layouts: &[FrameLayoutV1],
    declarations: Option<&[DeclarationBindingV1]>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    k.order(layouts, |layout| &layout.symbol)?;
    for layout in layouts {
        k.unit()?;
        origin(request, layout.origin, k)?;
        if let Some(declarations) = declarations {
            super::super::graph::declarations::find(declarations, &layout.symbol, k)?;
        }
        k.order(&layout.slots, |slot| &slot.name)?;
        for slot in &layout.slots {
            k.unit()?;
            k.ident(&slot.name)?;
            origin(request, slot.origin, k)?;
            match slot.kind {
                FrameSlotKindV1::Value(id)
                | FrameSlotKindV1::Environment(id)
                | FrameSlotKindV1::OwnedGuard(id) => {
                    k.find(&request.graph.nodes, &id, |node| &node.id)?
                        .ok_or(E::MissingReference)?;
                    if matches!(slot.kind, FrameSlotKindV1::OwnedGuard(_))
                        && !super::super::graph::joins::affine_request(request, id, k)?
                    {
                        return Err(E::GraphInvalid);
                    }
                }
                _ => {}
            }
        }
    }
    Ok(())
}

pub(in crate::semantic::target_resource) fn graph_opaque(
    request: &TypeEmissionRequest,
    options: &TargetRenderOptionsV1,
    validation: &RenderValidationContext,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    k.order(&validation.opaque_declarations, |item| &item.declaration)?;
    {
        #[cfg(test)]
        let _scan = super::preparation_scan_observer::begin(k.work.performed());
        for node in &request.graph.nodes {
            k.unit()?;
            #[cfg(test)]
            super::preparation_scan_observer::visit(node.id, k.work.performed());
            if let TypeShape::LibraryOpaque {
                identity,
                role,
                arguments,
                representation_contract,
            } = &node.shape
            {
                if !k.equal(arguments, &identity.type_arguments)? {
                    return Err(E::RequestMismatch);
                }
                opaque(
                    OpaqueShape {
                        declaration: &identity.declaration,
                        role: *role,
                        types: identity.type_arguments.len(),
                        consts: identity.const_arguments.len(),
                        representation: representation_contract,
                    },
                    options,
                    validation,
                    k,
                )?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
