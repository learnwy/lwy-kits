//! Graph-local IDs, concrete identities, member namespaces and shape laws.
use crate::semantic::validate::core::{
    Budget, RenderRejectCode, RenderRejected, ValidationIssue, reject, values::*,
};
use crate::semantic::{graph::*, request::*};
use std::collections::{BTreeMap, BTreeSet};
pub(in crate::semantic::validate) fn validate<'a>(
    r: &'a TypeEmissionRequest,
    budget: &mut Budget,
) -> Result<BTreeMap<TypeId, &'a TypeNode>, RenderRejected> {
    let g = &r.graph;
    require(
        g.schema == "lwy.semantic-types" && g.major == 1 && g.minor == 0,
        ValidationIssue::Schema,
    )?;
    require(revision(&g.semantics), ValidationIssue::Identity)?;
    let origins: BTreeSet<_> = r.origins.entries.iter().map(|e| e.id).collect();
    let mut nodes = BTreeMap::new();
    let mut identities = BTreeSet::new();
    let mut arities = BTreeMap::new();
    for node in &g.nodes {
        budget.charge(1)?;
        require(
            nodes.insert(node.id, node).is_none(),
            ValidationIssue::DuplicateType,
        )?;
        require(origins.contains(&node.origin), ValidationIssue::Origin)?;
        if let Some(i) = node.shape.identity() {
            budget.charge(i.type_arguments.len())?;
            budget.charge(i.const_arguments.len())?;
            budget.charge(i.argument_order.len())?;
            require(
                nominal_arguments_valid(
                    &i.argument_order,
                    i.type_arguments.len(),
                    i.const_arguments.len(),
                ),
                ValidationIssue::Specialization,
            )?;
            require(symbol(&i.declaration), ValidationIssue::Identity)?;
            require(identities.insert(i), ValidationIssue::Specialization)?;
            if let Some(prior) = arities.insert(&i.declaration, &i.argument_order) {
                budget.charge(prior.len())?;
                require(
                    same_nominal_formals(prior, &i.argument_order),
                    ValidationIssue::Specialization,
                )?;
            }
            let kind = match node.shape {
                TypeShape::Record { .. } => DeclarationKind::Record,
                TypeShape::Enum { .. } => DeclarationKind::Enum,
                TypeShape::Union { .. } => DeclarationKind::Union,
                TypeShape::Newtype { .. } => DeclarationKind::Newtype,
                _ => DeclarationKind::Record,
            };
            require(
                matches!(node.shape, TypeShape::LibraryOpaque { .. }) || i.declaration.kind == kind,
                ValidationIssue::Kind,
            )?;
        }
    }
    let mut symbols: BTreeSet<_> = identities.iter().map(|i| &i.declaration).collect();
    for alias in &g.aliases {
        budget.charge(1)?;
        require(
            symbol(&alias.symbol) && alias.symbol.kind == DeclarationKind::Alias,
            ValidationIssue::Identity,
        )?;
        require(symbols.insert(&alias.symbol), ValidationIssue::Name)?;
        require(
            nodes.contains_key(&alias.target),
            ValidationIssue::DanglingType,
        )?;
        require(origins.contains(&alias.origin), ValidationIssue::Origin)?;
    }
    let mut roots = BTreeSet::new();
    budget.charge(g.roots.len())?;
    for id in &g.roots {
        require(nodes.contains_key(id), ValidationIssue::DanglingType)?;
        require(roots.insert(id), ValidationIssue::DuplicateType)?;
    }
    for node in nodes.values() {
        let refs = budget.references(&node.shape)?;
        require(
            refs.iter().all(|id| nodes.contains_key(id)),
            ValidationIssue::DanglingType,
        )?;
        validate_shape(node, &nodes, &origins, budget)?;
    }
    super::topology::validate(&nodes, budget)?;
    Ok(nodes)
}
fn validate_shape(
    node: &TypeNode,
    nodes: &BTreeMap<TypeId, &TypeNode>,
    origins: &BTreeSet<OriginId>,
    budget: &mut Budget,
) -> Result<(), RenderRejected> {
    use TypeShape::*;
    for fields in node.shape.field_groups_iter() {
        let mut names = BTreeSet::new();
        let mut wires = BTreeSet::new();
        budget.charge(fields.len())?;
        for f in fields {
            require(
                ident(&f.name) && names.insert(&f.name) && wires.insert(&f.wire_name),
                ValidationIssue::Name,
            )?;
            require(origins.contains(&f.origin), ValidationIssue::Origin)?;
            require(
                !f.optional || !matches!(nodes[&f.ty].shape, Presence(_)),
                ValidationIssue::Presence,
            )?;
        }
    }
    if let Nullable(mut target) = node.shape {
        let mut seen = BTreeSet::new();
        loop {
            budget.charge(1)?;
            if !seen.insert(target) {
                break;
            }
            match &nodes[&target].shape {
                Nullable(_) | Scalar(ScalarKind::Json) => {
                    return Err(reject(
                        RenderRejectCode::GraphInvalid,
                        ValidationIssue::Presence,
                        Some(node.origin),
                    ));
                }
                Newtype { underlying, .. } => target = *underlying,
                _ => break,
            }
        }
    }
    match &node.shape {
        Nullable(t) => require(
            !matches!(nodes[t].shape, Nullable(_) | Scalar(ScalarKind::Json)),
            ValidationIssue::Presence,
        )?,
        Range(t) => require(
            matches!(
                nodes[t].shape,
                Scalar(
                    ScalarKind::Int8
                        | ScalarKind::Int16
                        | ScalarKind::Int32
                        | ScalarKind::Int64
                        | ScalarKind::UInt8
                        | ScalarKind::UInt16
                        | ScalarKind::UInt32
                        | ScalarKind::UInt64
                )
            ),
            ValidationIssue::Kind,
        )?,
        Enum { cases, .. } => {
            budget.charge(cases.len())?;
            let mut names = BTreeSet::new();
            let mut wires = BTreeSet::new();
            for c in cases {
                require(
                    ident(&c.name) && names.insert(&c.name) && wires.insert(&c.wire_name),
                    ValidationIssue::Name,
                )?;
            }
        }
        Union { cases, tag, .. } => {
            budget.charge(cases.len())?;
            let mut names = BTreeSet::new();
            let mut tags = BTreeSet::new();
            for c in cases {
                require(
                    ident(&c.name)
                        && names.insert(&c.name)
                        && tags.insert(&c.tag)
                        && c.fields.iter().all(|f| f.wire_name != *tag),
                    ValidationIssue::Name,
                )?;
            }
        }
        Resource(s) => require(
            symbol(s) && s.kind == DeclarationKind::ResourceKind,
            ValidationIssue::Kind,
        )?,
        RuntimeToken {
            resource: Some(t), ..
        } => require(matches!(nodes[t].shape, Resource(_)), ValidationIssue::Kind)?,
        Callable(c) => {
            budget.charge(c.effects.len())?;
            let mut ops = BTreeSet::new();
            require(
                c.effects.iter().all(|e| operation(e) && ops.insert(e)),
                ValidationIssue::Kind,
            )?;
        }
        LibraryOpaque {
            identity,
            representation_contract,
            ..
        } => {
            require(revision(representation_contract), ValidationIssue::Identity)?;
            require(symbol(&identity.declaration), ValidationIssue::Identity)?;
        }
        _ => {}
    }
    let mut derives = BTreeSet::new();
    budget.charge(node.derives.len())?;
    for derive in &node.derives {
        require(derives.insert(&derive.protocol), ValidationIssue::Kind)?;
        require(
            matches!(
                derive.protocol.as_str(),
                "Eq" | "Hash" | "Ord" | "StateData" | "Debug" | "Serializable"
            ) && (derive.protocol == "Serializable") == derive.codec_profile.is_some(),
            ValidationIssue::Kind,
        )?;
        if derive.protocol != "Serializable" {
            let mut pending = vec![node.id];
            let mut seen = BTreeSet::new();
            while let Some(id) = pending.pop() {
                budget.charge(1)?;
                if !seen.insert(id) {
                    continue;
                }
                let s = &nodes[&id].shape;
                let forbidden = matches!(
                    s,
                    Task { .. }
                        | Resource(_)
                        | Stream { .. }
                        | RuntimeToken { .. }
                        | LibraryOpaque { .. }
                ) || (derive.protocol != "Debug"
                    && matches!(s, Callable(_) | Codec { .. } | Scalar(ScalarKind::Regex)))
                    || (derive.protocol == "Ord"
                        && matches!(s, Range(_) | Map { .. } | Set(_) | Scalar(ScalarKind::Json)));
                if forbidden {
                    return Err(reject(
                        RenderRejectCode::GraphInvalid,
                        ValidationIssue::Kind,
                        Some(node.origin),
                    ));
                }
                let payload = budget.payload_references(s)?;
                pending.extend(payload);
            }
        }
    }
    Ok(())
}
