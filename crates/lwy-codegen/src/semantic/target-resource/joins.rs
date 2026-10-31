//! Operation, symbol, alias, layout and helper backlink agreement.
use super::{kernel::Kernel, *};
use crate::semantic::{graph::*, symbol::*, target_types::*};
use TargetResourceReadErrorV1 as E;
use std::collections::BTreeSet;
pub(super) fn validate(
    resource: &TargetTypeResourceV1,
    range: Option<&crate::semantic::range_protocol::RangeModuleApiV1>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if resource.api.schema != "lwy.target-type-api"
        || resource.api.major != 1
        || resource.api.minor != 0
        || !k.equal(&resource.api.dialect, &resource.request.dialect)?
    {
        return Err(E::ProjectionMismatch);
    }
    let mut operation_ids = BTreeSet::new();
    for link in &resource.operation_links {
        k.unit()?;
        if !operation_ids.insert(link.operation) {
            return Err(E::DuplicateKey);
        }
    }
    if resource.operation_links.len() < resource.api.operations.len() {
        return Err(E::MissingReference);
    }
    if resource.operation_links.len() > resource.api.operations.len() {
        return Err(E::ProjectionMismatch);
    }
    let mut used = BTreeSet::new();
    for (index, link) in resource.operation_links.iter().enumerate() {
        k.unit()?;
        if link.operation as usize != index {
            return Err(E::ProjectionMismatch);
        }
        let operation = &resource.api.operations[index];
        if link.definition.0 as usize >= resource.definitions.len() {
            return Err(E::MissingReference);
        }
        let definition = k
            .find(&resource.type_map, &operation.type_id, |entry| {
                &entry.type_id
            })?
            .ok_or(E::MissingReference)?;
        if link.definition != definition.definition
            || link.codec_identity.is_some() != operation.role.is_codec()
        {
            return Err(E::ProjectionMismatch);
        }
        let symbol = resource
            .symbol_bindings
            .get(link.symbol as usize)
            .ok_or(E::MissingReference)?;
        if !k.equal(&symbol.target, &operation.target)? {
            return Err(E::SymbolMismatch);
        }
        used.insert(link.symbol as usize);
        if operation.ownership.len() != operation.signature.parameters.len()
            || operation.return_ownership != operation.signature.return_ownership
        {
            return Err(E::ProjectionMismatch);
        }
        for (ownership, parameter) in operation
            .ownership
            .iter()
            .zip(&operation.signature.parameters)
        {
            k.unit()?;
            if *ownership != parameter.ownership {
                return Err(E::ProjectionMismatch);
            }
        }
        if operation.role == ValueOperationRoleV1::HashInternal
            && operation.visibility == TargetVisibilityV1::Public
        {
            return Err(E::SymbolMismatch);
        }
        if let Some(identity) = &link.codec_identity {
            let mut count = 0;
            for codec in &resource.codec_projections {
                k.unit()?;
                if k.equal(identity, &codec.identity)? {
                    count += 1;
                }
            }
            if count != 1 {
                return Err(E::ProjectionMismatch);
            }
        }
        for previous in resource.operation_links.iter().take(index) {
            let other = &resource.api.operations[previous.operation as usize];
            k.unit()?;
            if operation.type_id == other.type_id
                && operation.role == other.role
                && k.equal(&operation.member, &other.member)?
                && k.equal(&link.codec_identity, &previous.codec_identity)?
            {
                return Err(E::DuplicateKey);
            }
            if previous.symbol == link.symbol
                && (!k.equal(&operation.signature, &other.signature)?
                    || operation.visibility != other.visibility
                    || !k.equal(&operation.ownership, &other.ownership)?)
            {
                return Err(E::SymbolMismatch);
            }
        }
    }
    k.order(&resource.type_symbols, |symbol| &symbol.key)?;
    for symbol in &resource.type_symbols {
        k.unit()?;
        let node = k
            .find(&resource.request.graph.nodes, &symbol.key.ty, |node| {
                &node.id
            })?
            .ok_or(E::MissingReference)?;
        if let Some(member) = &symbol.key.member {
            k.ident(member).map_err(|error| {
                if error == E::Limit {
                    error
                } else {
                    E::SymbolMismatch
                }
            })?;
            if !matches!(
                symbol.key.role,
                SymbolRole::Constructor | SymbolRole::Accessor
            ) {
                return Err(E::SymbolMismatch);
            }
            let mut valid = false;
            match &node.shape {
                TypeShape::Record { fields, .. } if symbol.key.role == SymbolRole::Accessor => {
                    valid = k.find(fields, member, |field| &field.name)?.is_some();
                }
                TypeShape::Enum { cases, .. } => {
                    valid = k.find(cases, member, |case| &case.name)?.is_some();
                }
                TypeShape::Union { cases, .. } => {
                    for case in cases {
                        if k.equal(&case.name, member)?
                            || (symbol.key.role == SymbolRole::Accessor
                                && k.find(&case.fields, member, |field| &field.name)?.is_some())
                        {
                            valid = true;
                            break;
                        }
                    }
                }
                _ => {}
            }
            if !valid {
                return Err(E::SymbolMismatch);
            }
        }
        let (index, _) = super::artifacts::symbol(resource, &symbol.target, k)?;
        used.insert(index);
    }
    k.order(&resource.alias_symbols, |symbol| &symbol.symbol)?;
    for alias in &resource.alias_symbols {
        k.unit()?;
        let source = k
            .find(&resource.request.graph.aliases, &alias.symbol, |source| {
                &source.symbol
            })?
            .ok_or(E::SymbolMismatch)?;
        if source.target != alias.target {
            return Err(E::SymbolMismatch);
        }
        let (index, _) = super::artifacts::symbol(resource, &alias.emitted, k)?;
        used.insert(index);
    }
    for alias in &resource.request.graph.aliases {
        k.unit()?;
        if alias.visibility == Visibility::Public
            && k.find(&resource.alias_symbols, &alias.symbol, |symbol| {
                &symbol.symbol
            })?
            .is_none()
        {
            return Err(E::SymbolMismatch);
        }
    }
    k.canonical(&resource.layouts, |layout| &layout.symbol)?;
    k.order(&resource.api.frames, |frame| &frame.symbol)?;
    if resource.layouts.len() != resource.api.frames.len() {
        return Err(E::ProjectionMismatch);
    }
    for frame in &resource.api.frames {
        k.unit()?;
        let mut matching = None;
        for layout in &resource.layouts {
            if k.equal(&frame.symbol, &layout.symbol)? {
                matching = Some(layout);
                break;
            }
        }
        let layout = matching.ok_or(E::ProjectionMismatch)?;
        if frame.slots.len() != layout.slots.len() {
            return Err(E::ProjectionMismatch);
        }
        k.order(&layout.slots, |slot| &slot.name)?;
        if k.find(&resource.origins.entries, &layout.origin, |origin| {
            &origin.id
        })?
        .is_none()
        {
            return Err(E::MissingReference);
        }
        for (index, (slot, returned)) in layout.slots.iter().zip(&frame.slots).enumerate() {
            k.unit()?;
            k.ident(&slot.name)?;
            if returned.index as usize != index || !k.equal(&slot.name, &returned.name)? {
                return Err(E::ProjectionMismatch);
            }
            if k.find(&resource.origins.entries, &slot.origin, |origin| &origin.id)?
                .is_none()
            {
                return Err(E::MissingReference);
            }
            match slot.kind {
                FrameSlotKindV1::Value(id)
                | FrameSlotKindV1::OwnedGuard(id)
                | FrameSlotKindV1::Environment(id) => {
                    if k.find(&resource.type_map, &id, |entry| &entry.type_id)?
                        .is_none()
                    {
                        return Err(E::MissingReference);
                    }
                    if matches!(slot.kind, FrameSlotKindV1::OwnedGuard(_))
                        && !affine(resource, id, k)?
                    {
                        return Err(E::GraphInvalid);
                    }
                }
                _ => {}
            }
        }
        for target in [
            &frame.type_symbol,
            &frame.create,
            &frame.drop_values,
            &frame.transfer_guard,
        ] {
            let (index, _) = super::artifacts::symbol(resource, target, k)?;
            used.insert(index);
        }
    }
    if let Some(range) = range {
        for entry in &range.ranges {
            for operation in &entry.operations {
                let (index, _) =
                    super::artifacts::symbol(resource, &operation.target, k).map_err(|error| {
                        if error == E::Limit {
                            error
                        } else {
                            E::RangeMismatch
                        }
                    })?;
                used.insert(index);
            }
        }
    }
    if used.len() != resource.symbol_bindings.len() {
        return Err(E::SymbolMismatch);
    }
    Ok(())
}
fn affine(resource: &TargetTypeResourceV1, id: TypeId, k: &mut Kernel<'_, '_>) -> Result<bool, E> {
    affine_request(&resource.request, id, k)
}
pub(super) fn affine_request(
    request: &crate::semantic::request::TypeEmissionRequest,
    id: TypeId,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    let mut pending = super::wire_stack::Stack::new();
    pending.push(id);
    let mut seen = BTreeSet::new();
    while let Some(id) = pending.pop() {
        k.unit()?;
        if !seen.insert(id) {
            continue;
        }
        let node = k
            .find(&request.graph.nodes, &id, |node| &node.id)?
            .ok_or(E::MissingReference)?;
        if matches!(
            node.shape,
            TypeShape::Task { .. } | TypeShape::Resource(_) | TypeShape::Stream { .. }
        ) {
            return Ok(true);
        }
        if matches!(
            node.shape,
            TypeShape::Option(_) | TypeShape::Result { .. } | TypeShape::Outcome { .. }
        ) {
            for child in super::graph::references(&node.shape, true, k)? {
                pending.push(child);
            }
        }
    }
    Ok(false)
}
