//! Exact per-root source/schema projection, including the accepted Range append order.
use super::super::{kernel::Kernel, wire::codec::wire_stack::Stack, *};
use super::codec_shape::{legacy, project};
use crate::semantic::{codec_plan::*, graph::*, request::*};
use TargetResourceReadErrorV1 as E;
use std::collections::{BTreeMap, BTreeSet};
pub(in crate::semantic) fn plan(
    request: &TypeEmissionRequest,
    bindings: &[crate::semantic::range_protocol::RangeProtocolBindingV1],
    index: usize,
    k: &mut Kernel<'_, '_>,
) -> Result<CodecProjectionV1, E> {
    let codec = request.codecs.get(index).ok_or(E::ProjectionMismatch)?;
    if codec.identity.edition != "L1"
        || codec.identity.schema_version == 0
        || codec.identity.package.is_empty()
        || codec.identity.module.is_empty()
        || codec.identity.root_type.is_empty()
    {
        return Err(E::ProjectionMismatch);
    }
    let mut nodes = BTreeMap::new();
    for node in &request.graph.nodes {
        k.unit()?;
        nodes.insert(node.id, node);
    }
    let root = nodes.get(&codec.root).ok_or(E::MissingReference)?;
    if matches!(root.shape, TypeShape::Scalar(ScalarKind::Never)) {
        return Err(E::ProjectionMismatch);
    }
    let mut conversions = BTreeSet::new();
    for conversion in &codec.newtype_conversions {
        k.unit()?;
        let Some(TypeShape::Newtype { identity, .. }) =
            nodes.get(&conversion.ty).map(|node| &node.shape)
        else {
            return Err(E::ProjectionMismatch);
        };
        if !conversions.insert(conversion.ty)
            || k.equal(&conversion.to_wire, &conversion.from_wire)?
            || !k.equal(&conversion.to_wire.module, &identity.declaration.module)?
            || !k.equal(&conversion.from_wire.module, &identity.declaration.module)?
            || conversion.to_wire.kind != DeclarationKind::Function
            || conversion.from_wire.kind != DeclarationKind::Function
        {
            return Err(E::ProjectionMismatch);
        }
    }
    let mut reached = BTreeSet::new();
    let mut active = BTreeSet::new();
    let mut pending = Stack::new();
    pending.push((codec.root, false));
    while let Some((id, exit)) = pending.pop() {
        k.unit()?;
        if exit {
            active.remove(&id);
            continue;
        }
        if codec.identity.profile != CodecProfile::PortableJsonV1 && active.contains(&id) {
            return Err(E::ProjectionMismatch);
        }
        if !reached.insert(id) {
            continue;
        }
        active.insert(id);
        pending.push((id, true));
        let node = *nodes.get(&id).ok_or(E::MissingReference)?;
        if codec.identity.profile != CodecProfile::PortableJsonV1 {
            legacy(node, &nodes, k)?;
        }
        match &node.shape {
            TypeShape::Scalar(ScalarKind::Regex)
            | TypeShape::Callable(_)
            | TypeShape::Task { .. }
            | TypeShape::Resource(_)
            | TypeShape::Stream { .. }
            | TypeShape::RuntimeToken { .. }
            | TypeShape::Codec { .. }
            | TypeShape::LibraryOpaque { .. } => return Err(E::ProjectionMismatch),
            TypeShape::Newtype { .. } if !conversions.contains(&id) => {
                return Err(E::ProjectionMismatch);
            }
            TypeShape::Range(_)
                if codec.identity.profile != CodecProfile::PortableJsonV1
                    || k.find(bindings, &id, |binding| &binding.range)?.is_none() =>
            {
                return Err(E::RangeMismatch);
            }
            _ => {}
        }
        for child in super::super::graph::references(&node.shape, true, k)? {
            pending.push((child, false));
        }
    }
    for id in &conversions {
        k.unit()?;
        if !reached.contains(id) {
            return Err(E::ProjectionMismatch);
        }
    }
    let mut ids = BTreeMap::new();
    for (index, id) in reached.iter().enumerate() {
        k.unit()?;
        ids.insert(*id, SchemaId(u32::try_from(index).map_err(|_| E::Limit)?));
    }
    let mut definitions = BTreeMap::new();
    let mut source_nodes = Vec::new();
    let mut range_support = Vec::new();
    source_nodes
        .try_reserve_exact(reached.len().checked_mul(2).ok_or(E::Limit)?)
        .map_err(|_| E::Limit)?;
    range_support
        .try_reserve_exact(reached.len())
        .map_err(|_| E::Limit)?;
    for id in &reached {
        k.unit()?;
        source_nodes.push(CodecSourceNodeV1 {
            type_id: *id,
            schema_id: ids[id],
        });
        if let TypeShape::Range(integer) = nodes[id].shape {
            let binding = k
                .find(bindings, id, |binding| &binding.range)?
                .ok_or(E::RangeMismatch)?;
            let TypeShape::Scalar(kind) = nodes[&integer].shape else {
                return Err(E::RangeMismatch);
            };
            let canonical = match kind {
                ScalarKind::Int8 => "Int8",
                ScalarKind::Int16 => "Int16",
                ScalarKind::Int32 => "Int32",
                ScalarKind::Int64 => "Int64",
                ScalarKind::UInt8 => "UInt8",
                ScalarKind::UInt16 => "UInt16",
                ScalarKind::UInt32 => "UInt32",
                ScalarKind::UInt64 => "UInt64",
                _ => return Err(E::RangeMismatch),
            };
            let offset = reached
                .len()
                .checked_add(range_support.len().checked_mul(3).ok_or(E::Limit)?)
                .ok_or(E::Limit)?;
            let wire = SchemaId(u32::try_from(offset).map_err(|_| E::Limit)?);
            let boolean = SchemaId(wire.0.checked_add(1).ok_or(E::Limit)?);
            let u64 = SchemaId(wire.0.checked_add(2).ok_or(E::Limit)?);
            definitions.insert(
                ids[id],
                SchemaNode::Newtype {
                    name: format!("std.numbers.range.Range<{canonical}>"),
                    underlying: wire,
                },
            );
            definitions.insert(
                wire,
                SchemaNode::Record {
                    name: format!("std.numbers.range.RangeWireV1<{canonical}>"),
                    fields: vec![
                        SchemaField {
                            wire_name: "first".into(),
                            child: ids[&integer],
                            presence: FieldPresence::Required,
                        },
                        SchemaField {
                            wire_name: "count".into(),
                            child: u64,
                            presence: FieldPresence::Required,
                        },
                        SchemaField {
                            wire_name: "descending".into(),
                            child: boolean,
                            presence: FieldPresence::Required,
                        },
                        SchemaField {
                            wire_name: "magnitude".into(),
                            child: u64,
                            presence: FieldPresence::Required,
                        },
                    ],
                },
            );
            definitions.insert(boolean, SchemaNode::Scalar(ScalarKind::Bool));
            definitions.insert(u64, SchemaNode::Scalar(ScalarKind::UInt64));
            if !reached.contains(&binding.wire) {
                source_nodes.push(CodecSourceNodeV1 {
                    type_id: binding.wire,
                    schema_id: wire,
                });
            }
            range_support.push(RangeSchemaSupportV1 {
                range: *id,
                wire,
                r#bool: boolean,
                u64,
            });
        } else {
            definitions.insert(ids[id], project(nodes[id], &ids, &nodes, k)?);
        }
    }
    // Numeric source-ID order, including conversion-only support record associations.
    for index in 1..source_nodes.len() {
        let mut at = index;
        while at > 0 {
            k.unit()?;
            if source_nodes[at - 1].type_id < source_nodes[at].type_id {
                break;
            }
            if source_nodes[at - 1].type_id == source_nodes[at].type_id {
                return Err(E::ProjectionMismatch);
            }
            source_nodes.swap(at - 1, at);
            at -= 1;
        }
    }
    Ok(CodecProjectionV1 {
        request_index: u32::try_from(index).map_err(|_| E::Limit)?,
        root: codec.root,
        identity: k.copy(&codec.identity)?,
        descriptor: SchemaDescriptor {
            root: ids[&codec.root],
            definitions,
        },
        source_nodes,
        range_support,
    })
}
pub(in crate::semantic::target_resource) fn validate(
    resource: &TargetTypeResourceV1,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    eligibility(&resource.request, &resource.range_bindings, k)?;
    let mut indexes = BTreeSet::new();
    for projection in &resource.codec_projections {
        k.unit()?;
        if !indexes.insert(projection.request_index) {
            return Err(E::DuplicateKey);
        }
    }
    if resource.codec_projections.len() < resource.request.codecs.len() {
        return Err(E::MissingReference);
    }
    if resource.codec_projections.len() > resource.request.codecs.len() {
        return Err(E::ProjectionMismatch);
    }
    k.order(&resource.request.codecs, |codec| &codec.identity)?;
    for (index, projection) in resource.codec_projections.iter().enumerate() {
        k.unit()?;
        let expected = plan(&resource.request, &resource.range_bindings, index, k)?;
        if projection.request_index as usize >= resource.request.codecs.len() {
            return Err(E::MissingReference);
        }
        let limit = k.bytes;
        super::super::wire::codec::wire_write::visit(
            &projection.descriptor,
            limit,
            k.work,
            &mut |value, work| {
                if let Some(id) = value.as_any().downcast_ref::<SchemaId>() {
                    work.unit().map_err(|_| E::Limit)?;
                    if !projection.descriptor.definitions.contains_key(id) {
                        return Err(E::MissingReference);
                    }
                }
                Ok(())
            },
        )?;
        let mut source_ids = BTreeSet::new();
        for source in &projection.source_nodes {
            k.unit()?;
            if !source_ids.insert(source.type_id) {
                return Err(E::DuplicateKey);
            }
            if !projection
                .descriptor
                .definitions
                .contains_key(&source.schema_id)
                || k.find(&resource.request.graph.nodes, &source.type_id, |node| {
                    &node.id
                })?
                .is_none()
            {
                return Err(E::MissingReference);
            }
        }
        for source in &expected.source_nodes {
            if k.find(&projection.source_nodes, &source.type_id, |source| {
                &source.type_id
            })?
            .is_none()
            {
                return Err(E::MissingReference);
            }
        }
        if !k.equal(&projection.range_support, &expected.range_support)? {
            return Err(E::RangeMismatch);
        }
        if !k.equal(projection, &expected)? {
            return Err(E::ProjectionMismatch);
        }
    }
    Ok(())
}
pub(in crate::semantic::target_resource) fn eligibility(
    request: &TypeEmissionRequest,
    bindings: &[crate::semantic::range_protocol::RangeProtocolBindingV1],
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let mut nodes = BTreeMap::new();
    for node in &request.graph.nodes {
        k.unit()?;
        nodes.insert(node.id, node);
    }
    let mut roots = Stack::new();
    for node in &request.graph.nodes {
        k.unit()?;
        for derive in &node.derives {
            k.unit()?;
            if let Some(profile) = derive.codec_profile {
                roots.push((node.id, profile));
            }
        }
        if let TypeShape::Codec { value, profile } = node.shape {
            roots.push((value, profile));
        }
    }
    while let Some((root, profile)) = roots.pop() {
        k.unit()?;
        if matches!(
            nodes.get(&root).map(|node| &node.shape),
            Some(TypeShape::Scalar(ScalarKind::Never))
        ) {
            return Err(E::GraphInvalid);
        }
        let mut conversions = BTreeSet::new();
        for codec in &request.codecs {
            k.unit()?;
            if codec.root == root && codec.identity.profile == profile {
                for conversion in &codec.newtype_conversions {
                    k.unit()?;
                    conversions.insert(conversion.ty);
                }
            }
        }
        let mut pending = Stack::new();
        let mut seen = BTreeSet::new();
        let mut active = BTreeSet::new();
        pending.push((root, false));
        while let Some((id, exit)) = pending.pop() {
            k.unit()?;
            if exit {
                active.remove(&id);
                continue;
            }
            if profile != CodecProfile::PortableJsonV1 && active.contains(&id) {
                return Err(E::GraphInvalid);
            }
            if !seen.insert(id) {
                continue;
            }
            active.insert(id);
            pending.push((id, true));
            let node = *nodes.get(&id).ok_or(E::MissingReference)?;
            if profile != CodecProfile::PortableJsonV1 {
                legacy(node, &nodes, k).map_err(|error| {
                    if error == E::Limit {
                        error
                    } else {
                        E::GraphInvalid
                    }
                })?;
            }
            match node.shape {
                TypeShape::Scalar(ScalarKind::Regex)
                | TypeShape::Callable(_)
                | TypeShape::Task { .. }
                | TypeShape::Resource(_)
                | TypeShape::Stream { .. }
                | TypeShape::RuntimeToken { .. }
                | TypeShape::Codec { .. }
                | TypeShape::LibraryOpaque { .. } => return Err(E::GraphInvalid),
                TypeShape::Newtype { .. } if !conversions.contains(&id) => {
                    return Err(E::GraphInvalid);
                }
                TypeShape::Range(_)
                    if profile != CodecProfile::PortableJsonV1
                        || k.find(bindings, &id, |binding| &binding.range)?.is_none() =>
                {
                    return Err(E::RangeMismatch);
                }
                _ => {}
            }
            for child in super::super::graph::references(&node.shape, true, k)? {
                pending.push((child, false));
            }
        }
    }
    Ok(())
}
