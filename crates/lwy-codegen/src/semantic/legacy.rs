//! Additive legacy lane. Historical renderers and their options/order/docs stay unchanged.
use super::{
    graph::*,
    validate::{RenderRejectCode, RenderRejected, ValidatedRequest, ValidationIssue, reject},
};
use crate::{Constant, Decl, SwiftOptions, Ty};
use std::collections::{BTreeMap, BTreeSet};
/// Render unchanged legacy declarations using the historical TypeScript entry.
pub fn render_typescript(header: &str, constants: &[Constant], declarations: &[Decl]) -> String {
    crate::render_ts::render(header, constants, declarations)
}
/// Render unchanged legacy declarations using the historical Swift entry.
pub fn render_swift(
    options: &SwiftOptions<'_>,
    constants: &[Constant],
    declarations: &[Decl],
) -> String {
    crate::render_swift::render(options, constants, declarations)
}
fn lossy(n: &TypeNode) -> RenderRejected {
    reject(
        RenderRejectCode::UnsupportedCodec,
        ValidationIssue::LossyLegacy,
        Some(n.origin),
    )
}
pub(crate) fn check_node(
    n: &TypeNode,
    nodes: &BTreeMap<TypeId, &TypeNode>,
) -> Result<(), RenderRejected> {
    use TypeShape::*;
    let allowed = match &n.shape {
        Scalar(ScalarKind::String | ScalarKind::Bool | ScalarKind::Int32 | ScalarKind::Float64) => {
            true
        }
        List(_) | Nullable(_) => true,
        Map { key, .. } => matches!(nodes[key].shape, Scalar(ScalarKind::String)),
        Record { .. } | Union { .. } => {
            let fields: Vec<_> = n.shape.field_groups().into_iter().flatten().collect();
            fields.iter().all(|f| {
                f.visibility == Visibility::Public
                    && f.name == f.wire_name
                    && !(f.optional
                        && matches!(nodes[&f.ty].shape, Nullable(_) | Scalar(ScalarKind::Json)))
            })
        }
        Enum { cases, .. } => cases
            .iter()
            .all(|c| c.constructor_visibility == Visibility::Public && c.name == c.wire_name),
        _ => false,
    };
    if !allowed
        || n.shape
            .identity()
            .is_some_and(|i| !i.type_arguments.is_empty() || !i.const_arguments.is_empty())
    {
        return Err(lossy(n));
    }
    if let Union { cases, .. } = &n.shape {
        if cases
            .iter()
            .any(|c| c.constructor_visibility != Visibility::Public || c.name != c.tag)
        {
            return Err(lossy(n));
        }
    }
    Ok(())
}
/// Convert only the lossless semantic intersection to legacy declarations.
/// Reject aliases, exact64/Decimal/Json, generics, recursive layouts and ambiguous presence.
/// Graph metadata has no documentation field; existing Decl input must use the legacy entries.
pub fn declarations(valid: &ValidatedRequest<'_>) -> Result<Vec<Decl>, RenderRejected> {
    let g = &valid.request().graph;
    let nodes: BTreeMap<_, _> = g.nodes.iter().map(|n| (n.id, n)).collect();
    if !g.aliases.is_empty() {
        return Err(reject(
            RenderRejectCode::UnsupportedCodec,
            ValidationIssue::LossyLegacy,
            None,
        ));
    }
    let mut names = BTreeSet::new();
    let mut budget = super::validate::Budget::new(valid.request().limits.steps);
    for n in &g.nodes {
        check_graph(n.id, &nodes, &mut budget)?;
        if let Some(i) = n.shape.identity() {
            if !names.insert(i.declaration.declaration_path.last()) {
                return Err(lossy(n));
            }
        }
    }
    let mut out = vec![];
    for n in &g.nodes {
        let Some(i) = n.shape.identity() else {
            continue;
        };
        let name = i
            .declaration
            .declaration_path
            .last()
            .cloned()
            .ok_or_else(|| lossy(n))?;
        let fields = |fs: &[RenderedField]| -> Result<Vec<crate::Field>, RenderRejected> {
            fs.iter()
                .map(|f| {
                    Ok(crate::Field {
                        wire: f.wire_name.clone(),
                        doc: None,
                        ty: legacy_ty(f.ty, &nodes)?,
                        required: !f.optional,
                    })
                })
                .collect()
        };
        out.push(match &n.shape {
            TypeShape::Record { fields: fs, .. } => Decl::Struct {
                name,
                doc: None,
                fields: fields(fs)?,
            },
            TypeShape::Enum { cases, .. } => Decl::Enum {
                name,
                doc: None,
                variants: cases
                    .iter()
                    .map(|c| crate::Variant {
                        wire: c.wire_name.clone(),
                        doc: None,
                    })
                    .collect(),
            },
            TypeShape::Union { tag, cases, .. } => Decl::Union {
                name,
                doc: None,
                tag: tag.clone(),
                cases: cases
                    .iter()
                    .map(|c| {
                        Ok(crate::Case {
                            tag: c.tag.clone(),
                            doc: None,
                            fields: fields(&c.fields)?,
                        })
                    })
                    .collect::<Result<_, RenderRejected>>()?,
            },
            _ => return Err(lossy(n)),
        });
    }
    Ok(out)
}
fn legacy_ty(id: TypeId, nodes: &BTreeMap<TypeId, &TypeNode>) -> Result<Ty, RenderRejected> {
    // Walk unary wrappers iteratively so deeply nested public requests do not use the call stack.
    let mut wrappers = vec![];
    let mut current = id;
    let base = loop {
        let n = nodes[&current];
        if let Some(i) = n.shape.identity() {
            break Ty::Named(
                i.declaration
                    .declaration_path
                    .last()
                    .cloned()
                    .ok_or_else(|| lossy(n))?,
            );
        }
        match &n.shape {
            TypeShape::Scalar(ScalarKind::String) => break Ty::String,
            TypeShape::Scalar(ScalarKind::Bool) => break Ty::Bool,
            TypeShape::Scalar(ScalarKind::Int32) => break Ty::Int,
            TypeShape::Scalar(ScalarKind::Float64) => break Ty::Float,
            TypeShape::List(t) => {
                wrappers.push(0);
                current = *t;
            }
            TypeShape::Nullable(t) => {
                wrappers.push(1);
                current = *t;
            }
            TypeShape::Map { value, .. } => {
                wrappers.push(2);
                current = *value;
            }
            _ => return Err(lossy(n)),
        }
    };
    Ok(wrappers.into_iter().rev().fold(base, |t, wrap| match wrap {
        0 => Ty::Array(Box::new(t)),
        1 => Ty::Nullable(Box::new(t)),
        _ => Ty::Map(Box::new(t)),
    }))
}

pub(crate) fn check_graph(
    root: TypeId,
    nodes: &BTreeMap<TypeId, &TypeNode>,
    budget: &mut super::validate::Budget,
) -> Result<(), RenderRejected> {
    let mut active = BTreeSet::new();
    let mut done = BTreeSet::new();
    let mut stack = vec![(root, false)];
    while let Some((id, exit)) = stack.pop() {
        budget.charge(1)?;
        if exit {
            active.remove(&id);
            done.insert(id);
            continue;
        }
        if done.contains(&id) {
            continue;
        }
        if !active.insert(id) {
            return Err(lossy(nodes[&id]));
        }
        check_node(nodes[&id], nodes)?;
        stack.push((id, true));
        let refs = nodes[&id].shape.references();
        budget.charge(refs.len())?;
        stack.extend(refs.into_iter().map(|t| (t, false)));
    }
    Ok(())
}
