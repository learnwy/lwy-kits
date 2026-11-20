//! Operation, symbol, alias, layout and helper backlink agreement.
use super::super::{kernel::Kernel, *};
use super::provenance::{artifacts::SymbolIndex, provenance_table::OriginIndex};
use crate::semantic::{graph::*, symbol::*, target_types::*};
use TargetResourceReadErrorV1 as E;
use std::collections::{BTreeMap, BTreeSet};
pub(in crate::semantic::target_resource) fn validate(
    resource: &TargetTypeResourceV1,
    graph: &BTreeMap<TypeId, usize>,
    origins: &OriginIndex<'_>,
    symbols: &SymbolIndex<'_>,
    range: Option<&crate::semantic::range_protocol::RangeModuleApiV1>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if resource.api.schema != "lwy.target-type-api"
        || resource.api.major != 1
        || resource.api.minor != if resource.minor == 2 { 1 } else { 0 }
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
    let mut by_role = BTreeMap::new();
    let mut by_symbol = BTreeMap::<u32, usize>::new();
    // One link per operation. Each link points to the previous candidate with
    // the same fixed-width type and role, leaving variable keys metered.
    k.admit_items(resource.operation_links.len() as u64)?;
    let mut prior_role = Vec::new();
    prior_role
        .try_reserve_exact(resource.operation_links.len())
        .map_err(|_| E::Limit)?;
    for (index, link) in resource.operation_links.iter().enumerate() {
        k.unit()?;
        if link.operation as usize != index {
            return Err(E::ProjectionMismatch);
        }
        let operation = &resource.api.operations[index];
        if operation.role == ValueOperationRoleV1::CodecValue {
            if resource.minor != 2
                || operation.member.is_some()
                || operation.signature.context != TargetContextV1::Call
                || !operation.signature.parameters.is_empty()
                || operation.signature.return_ownership != ReturnOwnership::Value
            {
                return Err(E::ProjectionMismatch);
            }
            let identity = link.codec_identity.as_ref().ok_or(E::MissingReference)?;
            let mut codec = None;
            for candidate in &resource.codec_projections {
                k.unit()?;
                if k.equal(&candidate.identity, identity)? {
                    if codec.is_some() {
                        return Err(E::DuplicateKey);
                    }
                    codec = Some(candidate);
                }
            }
            let codec = codec.ok_or(E::MissingReference)?;
            let TargetTypeRefV1::Graph(result) = &operation.signature.returns else {
                return Err(E::ProjectionMismatch);
            };
            k.unit()?;
            let row = *graph.get(result).ok_or(E::MissingReference)?;
            let node = &resource.request.graph.nodes[row];
            if codec.root != operation.type_id
                || !matches!(&node.shape, TypeShape::Codec { value, profile } if *value == codec.root && *profile == identity.profile)
            {
                return Err(E::ProjectionMismatch);
            }
        }
        if link.definition.0 as usize >= resource.definitions.len() {
            return Err(E::MissingReference);
        }
        k.unit()?;
        let row = *graph.get(&operation.type_id).ok_or(E::MissingReference)?;
        let definition = &resource.type_map[row];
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
        let same_role = by_role.insert((operation.type_id, operation.role), index);
        prior_role.push(same_role);
        let mut candidate = same_role;
        while let Some(row) = candidate {
            k.unit()?;
            let previous = &resource.operation_links[row];
            let other = &resource.api.operations[row];
            if k.equal(&operation.member, &other.member)?
                && k.equal(&link.codec_identity, &previous.codec_identity)?
            {
                return Err(E::DuplicateKey);
            }
            candidate = prior_role[row];
        }
        // Every accepted alias of a target symbol has the same signature,
        // visibility and ownership as its first occurrence.
        k.unit()?;
        if let Some(&row) = by_symbol.get(&link.symbol) {
            let other = &resource.api.operations[row];
            if !k.equal(&operation.signature, &other.signature)?
                || operation.visibility != other.visibility
                || !k.equal(&operation.ownership, &other.ownership)?
            {
                return Err(E::SymbolMismatch);
            }
        } else {
            by_symbol.insert(link.symbol, index);
        }
    }
    k.order(&resource.type_symbols, |symbol| &symbol.key)?;
    for symbol in &resource.type_symbols {
        k.unit()?;
        let row = *graph.get(&symbol.key.ty).ok_or(E::MissingReference)?;
        let node = &resource.request.graph.nodes[row];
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
        let (index, _) = super::provenance::artifacts::symbol(symbols, &symbol.target, k)?;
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
        let (index, _) = super::provenance::artifacts::symbol(symbols, &alias.emitted, k)?;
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
    let layouts = k.canonical_keys(&resource.layouts, |layout| &layout.symbol)?;
    k.order(&resource.api.frames, |frame| &frame.symbol)?;
    if resource.layouts.len() != resource.api.frames.len() {
        return Err(E::ProjectionMismatch);
    }
    for frame in &resource.api.frames {
        k.unit()?;
        let key = k.key(&frame.symbol)?;
        let layout = layouts.find(&key, k)?.ok_or(E::ProjectionMismatch)?;
        if frame.slots.len() != layout.slots.len() {
            return Err(E::ProjectionMismatch);
        }
        k.order(&layout.slots, |slot| &slot.name)?;
        k.unit()?;
        if !origins.contains_key(&layout.origin) {
            return Err(E::MissingReference);
        }
        for (index, (slot, returned)) in layout.slots.iter().zip(&frame.slots).enumerate() {
            k.unit()?;
            k.ident(&slot.name)?;
            if returned.index as usize != index || !k.equal(&slot.name, &returned.name)? {
                return Err(E::ProjectionMismatch);
            }
            k.unit()?;
            if !origins.contains_key(&slot.origin) {
                return Err(E::MissingReference);
            }
            match slot.kind {
                FrameSlotKindV1::Value(id)
                | FrameSlotKindV1::OwnedGuard(id)
                | FrameSlotKindV1::Environment(id) => {
                    k.unit()?;
                    if !graph.contains_key(&id) {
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
            let (index, _) = super::provenance::artifacts::symbol(symbols, target, k)?;
            used.insert(index);
        }
    }
    if let Some(range) = range {
        for entry in &range.ranges {
            for operation in &entry.operations {
                let (index, _) =
                    super::provenance::artifacts::symbol(symbols, &operation.target, k).map_err(
                        |error| {
                            if error == E::Limit {
                                error
                            } else {
                                E::RangeMismatch
                            }
                        },
                    )?;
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
pub(in crate::semantic::target_resource) fn affine_request(
    request: &crate::semantic::request::TypeEmissionRequest,
    id: TypeId,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    let mut pending = super::super::wire::codec::wire_stack::Stack::new();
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
