//! Iterative wire eligibility and finite schema projection.
use super::*;
use crate::semantic::{
    graph::*,
    request::*,
    validate::{Budget, RenderRejectCode, RenderRejected, ValidationIssue, reject},
};
use std::collections::{BTreeMap, BTreeSet};
fn bad(issue: ValidationIssue, node: &TypeNode) -> RenderRejected {
    reject(RenderRejectCode::UnsupportedCodec, issue, Some(node.origin))
}
pub(crate) fn plan(
    r: &TypeEmissionRequest,
    nodes: &BTreeMap<TypeId, &TypeNode>,
    budget: &mut Budget,
) -> Result<Vec<CodecPlan>, RenderRejected> {
    let mut identities = BTreeSet::new();
    let mut result = vec![];
    budget.charge(r.codecs.len())?;
    for c in &r.codecs {
        if c.identity.edition != "L1"
            || c.identity.schema_version == 0
            || [
                &c.identity.package,
                &c.identity.module,
                &c.identity.root_type,
            ]
            .iter()
            .any(|s| s.is_empty())
            || !identities.insert(&c.identity)
        {
            return Err(reject(
                RenderRejectCode::ContractMismatch,
                ValidationIssue::Codec,
                None,
            ));
        }
        let root = nodes.get(&c.root).ok_or_else(|| {
            reject(
                RenderRejectCode::GraphInvalid,
                ValidationIssue::DanglingType,
                None,
            )
        })?;
        let mut conversions = BTreeMap::new();
        budget.charge(c.newtype_conversions.len())?;
        for cv in &c.newtype_conversions {
            let Some(TypeShape::Newtype { identity, .. }) = nodes.get(&cv.ty).map(|n| &n.shape)
            else {
                return Err(bad(ValidationIssue::Conversion, root));
            };
            if conversions.insert(cv.ty, cv).is_some()
                || cv.to_wire == cv.from_wire
                || !super::super::validate::valid_conversion_symbol(
                    &cv.to_wire,
                    &identity.declaration.module,
                )
                || !super::super::validate::valid_conversion_symbol(
                    &cv.from_wire,
                    &identity.declaration.module,
                )
            {
                return Err(bad(ValidationIssue::Conversion, root));
            }
        }
        if c.identity.profile != CodecProfile::PortableJsonV1 {
            crate::semantic::legacy::check_graph(c.root, nodes, budget)?;
        }
        let reachable = reachable(c.root, c.identity.profile, &conversions, nodes, budget)?;
        if conversions.keys().any(|id| !reachable.contains(id)) {
            return Err(bad(ValidationIssue::Conversion, root));
        }
        let ids: BTreeMap<_, _> = reachable
            .iter()
            .enumerate()
            .map(|(i, id)| (*id, SchemaId(i as u32)))
            .collect();
        let mut definitions = BTreeMap::new();
        for id in reachable {
            budget.charge(1)?;
            budget.admit_payload_references(&nodes[&id].shape)?;
            if let TypeShape::Enum { cases, .. } = &nodes[&id].shape {
                budget.charge(cases.len())?;
            }
            definitions.insert(ids[&id], project(nodes[&id], &ids, nodes)?);
        }
        result.push(CodecPlan {
            root: c.root,
            identity: c.identity.clone(),
            schema: SchemaDescriptor {
                root: ids[&c.root],
                definitions,
            },
            newtype_conversions: c.newtype_conversions.clone(),
        });
    }
    // Derivation eligibility does not require inventing a named codec identity.
    for node in nodes.values() {
        budget.charge(1 + node.derives.len())?;
        let mut profiles: Vec<_> = node
            .derives
            .iter()
            .filter_map(|d| d.codec_profile)
            .collect();
        if let TypeShape::Codec { value, profile } = &node.shape {
            let conversions = conversions_for(*value, *profile, &r.codecs);
            reachable(*value, *profile, &conversions, nodes, budget)?;
        }
        profiles.sort();
        profiles.dedup();
        for profile in profiles {
            let conversions = conversions_for(node.id, profile, &r.codecs);
            reachable(node.id, profile, &conversions, nodes, budget)?;
        }
    }
    Ok(result)
}
fn conversions_for(
    root: TypeId,
    profile: CodecProfile,
    codecs: &[CodecRequest],
) -> BTreeMap<TypeId, &NewtypeConversion> {
    codecs
        .iter()
        .filter(|c| c.root == root && c.identity.profile == profile)
        .flat_map(|c| c.newtype_conversions.iter().map(|cv| (cv.ty, cv)))
        .collect()
}
fn reachable(
    root: TypeId,
    profile: CodecProfile,
    conversions: &BTreeMap<TypeId, &NewtypeConversion>,
    nodes: &BTreeMap<TypeId, &TypeNode>,
    budget: &mut Budget,
) -> Result<BTreeSet<TypeId>, RenderRejected> {
    if profile != CodecProfile::PortableJsonV1 {
        crate::semantic::legacy::check_graph(root, nodes, budget)?;
    }
    if matches!(nodes[&root].shape, TypeShape::Scalar(ScalarKind::Never)) {
        return Err(bad(ValidationIssue::Codec, nodes[&root]));
    }
    let mut seen = BTreeSet::new();
    let mut pending = vec![root];
    while let Some(id) = pending.pop() {
        budget.charge(1)?;
        if !seen.insert(id) {
            continue;
        }
        let node = nodes[&id];
        match &node.shape {
            TypeShape::Scalar(ScalarKind::Regex)
            | TypeShape::Callable(_)
            | TypeShape::Range(_)
            | TypeShape::Task { .. }
            | TypeShape::Resource(_)
            | TypeShape::Stream { .. }
            | TypeShape::RuntimeToken { .. }
            | TypeShape::Codec { .. }
            | TypeShape::LibraryOpaque { .. } => return Err(bad(ValidationIssue::Codec, node)),
            TypeShape::Newtype { .. } if !conversions.contains_key(&id) => {
                return Err(bad(ValidationIssue::Conversion, node));
            }
            _ => {}
        }
        let children = budget.payload_references(&node.shape)?;
        pending.extend(children);
    }
    Ok(seen)
}
fn project(
    n: &TypeNode,
    ids: &BTreeMap<TypeId, SchemaId>,
    nodes: &BTreeMap<TypeId, &TypeNode>,
) -> Result<SchemaNode, RenderRejected> {
    use TypeShape::*;
    let name = || {
        n.shape
            .identity()
            .map(|i| i.declaration.declaration_path.join("."))
            .unwrap_or_default()
    };
    let fields = |fs: &[RenderedField]| {
        fs.iter()
            .map(|f| SchemaField {
                wire_name: f.wire_name.clone(),
                child: ids[&f.ty],
                presence: if f.optional {
                    FieldPresence::Optional
                } else {
                    FieldPresence::Required
                },
            })
            .collect()
    };
    Ok(match &n.shape {
        Scalar(ScalarKind::Never) => SchemaNode::Never,
        Scalar(k) => SchemaNode::Scalar(*k),
        Tuple(ts) => SchemaNode::Tuple(ts.iter().map(|t| ids[t]).collect()),
        Array { element, length } => SchemaNode::Array {
            element: ids[element],
            length: Some(*length),
        },
        List(t) => SchemaNode::Array {
            element: ids[t],
            length: None,
        },
        Map { key, value } => SchemaNode::Map {
            key: ids[key],
            value: ids[value],
            representation: if matches!(nodes[key].shape, Scalar(ScalarKind::String)) {
                MapRepresentation::StringObject
            } else {
                MapRepresentation::EntryArray
            },
        },
        Set(t) => SchemaNode::Set(ids[t]),
        Option(t) => SchemaNode::Option(ids[t]),
        Nullable(t) => SchemaNode::Nullable(ids[t]),
        Presence(t) => SchemaNode::Presence(ids[t]),
        Result { ok, error } => SchemaNode::Result {
            ok: ids[ok],
            error: ids[error],
        },
        Outcome { success, error } => SchemaNode::Outcome {
            success: ids[success],
            error: ids[error],
        },
        Record { fields: fs, .. } => SchemaNode::Record {
            name: name(),
            fields: fields(fs),
        },
        Enum { cases, .. } => SchemaNode::Enum {
            name: name(),
            wire_values: cases.iter().map(|c| c.wire_name.clone()).collect(),
        },
        Union { tag, cases, .. } => SchemaNode::Union {
            name: name(),
            tag: tag.clone(),
            cases: cases
                .iter()
                .map(|c| SchemaCase {
                    tag: c.tag.clone(),
                    payload: fields(&c.fields),
                })
                .collect(),
        },
        Newtype { underlying, .. } => SchemaNode::Newtype {
            name: name(),
            underlying: ids[underlying],
        },
        _ => return Err(bad(ValidationIssue::Codec, n)),
    })
}
