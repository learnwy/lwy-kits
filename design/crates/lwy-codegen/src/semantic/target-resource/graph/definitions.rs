//! Complete finite request/support definition closure and exact request-local maps.
use super::super::{kernel::Kernel, wire::codec::wire_write, *};
use crate::semantic::{graph::*, target_types::*};
use TargetResourceReadErrorV1 as E;
use std::collections::{BTreeMap, BTreeSet};
pub(in crate::semantic::target_resource) struct DefinitionInputs<'a> {
    pub request: &'a crate::semantic::request::TypeEmissionRequest,
    pub declarations: &'a [DeclarationBindingV1],
    pub definitions: &'a [DefinitionV1],
    pub type_map: &'a [TypeMapEntryV1],
}
pub(in crate::semantic::target_resource) fn validate(
    resource: &TargetTypeResourceV1,
    graph: &mut BTreeMap<TypeId, usize>,
    references: &mut super::super::model::key_index::KeyIndex<DefinitionIdV1>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    validate_core(
        &DefinitionInputs {
            request: &resource.request,
            declarations: &resource.declarations,
            definitions: &resource.definitions,
            type_map: &resource.type_map,
        },
        graph,
        references,
        k,
    )?;
    reachable(resource, references, k)
}
pub(in crate::semantic::target_resource) fn validate_core(
    resource: &DefinitionInputs<'_>,
    graph: &mut BTreeMap<TypeId, usize>,
    references: &mut super::super::model::key_index::KeyIndex<DefinitionIdV1>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    *references = super::super::model::key_index::KeyIndex::new(resource.definitions.len())?;
    if resource.request.graph.nodes.len() as u64 > resource.request.limits.type_nodes {
        return Err(E::Limit);
    }
    if resource.definitions.len() as u64 > resource.request.limits.type_nodes {
        return Err(E::Limit);
    }
    let mut map_ids = BTreeSet::new();
    for entry in resource.type_map {
        k.unit()?;
        if !map_ids.insert(entry.type_id) {
            return Err(E::DuplicateKey);
        }
    }
    if resource.type_map.len() < resource.request.graph.nodes.len() {
        return Err(E::MissingReference);
    }
    if resource.type_map.len() > resource.request.graph.nodes.len() {
        return Err(E::ProjectionMismatch);
    }
    let mut previous = None;
    for (index, node) in resource.request.graph.nodes.iter().enumerate() {
        k.unit()?;
        if previous.is_some_and(|old| old == node.id) {
            return Err(E::DuplicateKey);
        }
        if previous.is_some_and(|old| old > node.id) {
            return Err(E::Encoding);
        }
        previous = Some(node.id);
        graph.insert(node.id, index);
    }
    let mut original_to_dense = BTreeMap::new();
    for (index, entry) in resource.type_map.iter().enumerate() {
        k.unit()?;
        if entry.definition.0 as usize >= resource.definitions.len() {
            return Err(E::MissingReference);
        }
        if !graph.contains_key(&entry.type_id) {
            return Err(E::MissingReference);
        }
        if entry.type_id != resource.request.graph.nodes[index].id
            || entry.definition.0 as usize != index
        {
            return Err(E::ProjectionMismatch);
        }
        original_to_dense.insert(entry.type_id, TypeId(entry.definition.0));
        let reference = TargetTypeRefV1::Graph(entry.type_id);
        references.insert(k.key(&reference)?, entry.definition, k.work)?;
    }
    let mut nodes = Vec::new();
    nodes
        .try_reserve_exact(resource.definitions.len())
        .map_err(|_| E::Limit)?;
    let mut library_keys: Vec<Vec<u8>> = Vec::new();
    library_keys
        .try_reserve_exact(resource.definitions.len())
        .map_err(|_| E::Limit)?;
    for (index, definition) in resource.definitions.iter().enumerate() {
        k.unit()?;
        if definition.id.0 as usize != index {
            return Err(if (definition.id.0 as usize) < index {
                E::DuplicateKey
            } else {
                E::ProjectionMismatch
            });
        }
        if let DefinitionBodyV1::LibraryInstance { reference, .. }
        | DefinitionBodyV1::InternalHasherBorrow { reference, .. } = &definition.body
        {
            if index < resource.type_map.len()
                || !matches!(reference, TargetTypeRefV1::Library { .. })
            {
                return Err(E::ProjectionMismatch);
            }
            let key = k.key(reference)?;
            if let Some(previous) = library_keys.last() {
                let order = k.work.compare_bytes(previous, &key).map_err(|_| E::Limit)?;
                if order.is_eq() {
                    return Err(E::DuplicateKey);
                }
                if order.is_gt() {
                    return Err(E::Encoding);
                }
            }
            library_keys.push(key);
            references.insert(k.key(reference)?, definition.id, k.work)?;
        }
        match &definition.body {
            DefinitionBodyV1::RequestNode { type_id } => {
                if index >= resource.type_map.len() || *type_id != resource.type_map[index].type_id
                {
                    return Err(E::ProjectionMismatch);
                }
                let mut node = k.copy(&resource.request.graph.nodes[index])?;
                node.id = TypeId(definition.id.0);
                super::graph::rewrite(&mut node.shape, &original_to_dense, k)?;
                nodes.push(node);
            }
            DefinitionBodyV1::InternalHasherBorrow { reference, .. } => {
                if !matches!(reference, TargetTypeRefV1::Library { arguments, .. } if arguments.is_empty())
                {
                    return Err(E::GraphInvalid);
                }
            }
            DefinitionBodyV1::LibraryInstance {
                reference: _,
                origin,
                derives,
                shape,
            } => {
                let bytes = k.key(shape)?;
                let document = super::super::wire::codec::wire_parse::parse(&bytes, k.work)?;
                let shape = super::super::wire::codec::wire_read::Reader::new(document, k.work)?
                    .decode::<TypeShape>()?;
                nodes.push(TypeNode {
                    id: TypeId(definition.id.0),
                    origin: *origin,
                    shape,
                    derives: k.copy(derives)?,
                });
            }
        }
    }
    for definition in resource.definitions {
        if let DefinitionBodyV1::LibraryInstance {
            reference, shape, ..
        } = &definition.body
        {
            super::super::kernel::internal_hasher::reject_reference(
                reference,
                resource.definitions,
                k,
            )?;
            for non_value in resource.definitions {
                k.unit()?;
                if let DefinitionBodyV1::InternalHasherBorrow {
                    reference: TargetTypeRefV1::Library { declaration, .. },
                    ..
                } = &non_value.body
                {
                    super::super::kernel::internal_hasher::reject_symbols(shape, declaration, k)?;
                }
            }
            super::super::model::shape_map::bind(
                reference,
                shape,
                references,
                resource.declarations,
                k,
            )?;
        }
    }
    let mut origins = BTreeSet::new();
    for origin in &resource.request.origins.entries {
        k.unit()?;
        if !origins.insert(origin.id) {
            return Err(E::DuplicateKey);
        }
    }
    super::graph::validate(&nodes, &origins, k)?;
    identities(
        &nodes,
        IdentityDomain::ResourcePrefix(resource.type_map.len()),
        k,
    )?;
    let mut roots = BTreeSet::new();
    for root in &resource.request.graph.roots {
        k.unit()?;
        if !graph.contains_key(root) {
            return Err(E::MissingReference);
        }
        if !roots.insert(*root) {
            return Err(E::GraphInvalid);
        }
    }
    k.order(&resource.request.graph.aliases, |alias| &alias.symbol)?;
    for alias in &resource.request.graph.aliases {
        k.unit()?;
        if !graph.contains_key(&alias.target) || !origins.contains(&alias.origin) {
            return Err(E::MissingReference);
        }
        if alias.symbol.kind != DeclarationKind::Alias {
            return Err(E::GraphInvalid);
        }
    }
    Ok(())
}
fn reachable(
    resource: &TargetTypeResourceV1,
    references: &super::super::model::key_index::KeyIndex<DefinitionIdV1>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let bytes = k.bytes;
    let mut used = BTreeSet::new();
    let mut pending = super::super::wire::codec::wire_stack::Stack::new();
    wire_write::visit(&resource.api, bytes, k.work, &mut |value, work| {
        if let Some(reference) = value.as_any().downcast_ref::<TargetTypeRefV1>() {
            let mut k = Kernel { work, bytes };
            let key = k.key(reference)?;
            let id = *references.get(&key, k.work)?.ok_or(E::MissingReference)?;
            if used.insert(id) {
                pending.push(id);
            }
        }
        Ok(())
    })?;
    while let Some(id) = pending.pop() {
        k.unit()?;
        if let DefinitionBodyV1::LibraryInstance {
            shape, reference, ..
        } = &resource.definitions[id.0 as usize].body
        {
            let bytes = k.bytes;
            wire_write::visit(shape, bytes, k.work, &mut |value, work| {
                if let Some(id) = value.as_any().downcast_ref::<DefinitionIdV1>() {
                    work.unit().map_err(|_| E::Limit)?;
                    if id.0 as usize >= resource.definitions.len() {
                        return Err(E::MissingReference);
                    }
                    if used.insert(*id) {
                        pending.push(*id);
                    }
                }
                Ok(())
            })?;
            wire_write::visit(reference, bytes, k.work, &mut |value, work| {
                if let Some(reference) = value.as_any().downcast_ref::<TargetTypeRefV1>() {
                    let mut k = Kernel { work, bytes };
                    let key = k.key(reference)?;
                    let id = *references.get(&key, k.work)?.ok_or(E::MissingReference)?;
                    if used.insert(id) {
                        pending.push(id);
                    }
                }
                Ok(())
            })?;
        }
    }
    for definition in resource.definitions.iter().skip(resource.type_map.len()) {
        k.unit()?;
        if !used.contains(&definition.id) {
            return Err(E::GraphInvalid);
        }
    }
    Ok(())
}

/// The original prefix uses exact nominal identity; support bodies retain equivalence checks.
#[derive(Clone, Copy)]
pub(in crate::semantic::target_resource) enum IdentityDomain {
    /// Preserve the accepted resource pass's work order and prefix/support distinction.
    ResourcePrefix(usize),
    /// Every original ordinary-graph inspection is charged, including scalar nodes.
    #[cfg(any(
        test,
        feature = "semantic-cpp",
        feature = "semantic-kotlin",
        feature = "semantic-rust",
        feature = "semantic-swift"
    ))]
    OriginalGraph,
}
pub(in crate::semantic::target_resource) fn identities(
    nodes: &[TypeNode],
    domain: IdentityDomain,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let original_prefix = match domain {
        IdentityDomain::ResourcePrefix(prefix) => prefix,
        #[cfg(any(
            test,
            feature = "semantic-cpp",
            feature = "semantic-kotlin",
            feature = "semantic-rust",
            feature = "semantic-swift"
        ))]
        IdentityDomain::OriginalGraph => nodes.len(),
    };
    for (index, node) in nodes.iter().enumerate() {
        #[cfg(any(
            test,
            feature = "semantic-cpp",
            feature = "semantic-kotlin",
            feature = "semantic-rust",
            feature = "semantic-swift"
        ))]
        if matches!(domain, IdentityDomain::OriginalGraph) {
            k.unit()?;
        }
        if let Some(identity) = node.shape.identity() {
            for (other_index, other) in nodes.iter().enumerate().take(index) {
                k.unit()?;
                if let Some(other_identity) = other.shape.identity() {
                    let original = other_index < original_prefix && index < original_prefix;
                    if (original && k.equal(identity, other_identity)?)
                        || (!original
                            && super::super::model::equivalence::identity(
                                identity,
                                other_identity,
                                nodes,
                                k,
                            )?
                            && !super::super::model::equivalence::equal(
                                node.id, other.id, nodes, k,
                            )?)
                    {
                        return Err(E::GraphInvalid);
                    }
                }
            }
        }
    }
    Ok(())
}
