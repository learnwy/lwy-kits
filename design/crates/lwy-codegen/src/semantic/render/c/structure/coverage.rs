//! Required C layout operations, independent of the names emitted by each writer.
use super::layout::Layouts;
use crate::semantic::render::c::context::*;
use crate::semantic::{graph::*, symbol::*, validate::*};
use std::collections::BTreeSet;
pub(in crate::semantic::render::c) fn required(
    valid: &ValidatedRequest<'_>,
    layouts: &Layouts,
) -> Result<Vec<SymbolKey>, RenderRejected> {
    let mut keys = BTreeSet::new();
    let mut add = |ty, role, member: Option<&str>| {
        keys.insert(SymbolKey {
            ty,
            role,
            member: member.map(String::from),
        });
    };
    for node in &valid.request().graph.nodes {
        let id = node.id;
        add(id, SymbolRole::Type, None);
        let Some(index) = layouts.types.get(&id) else {
            continue;
        };
        add(id, SymbolRole::Clone, None);
        add(id, SymbolRole::Release, None);
        if layouts.definitions[*index].port == "never" {
            continue;
        }
        match &node.shape {
            TypeShape::Newtype { .. } => {}
            TypeShape::Record { fields, .. } => {
                if fields.iter().all(|f| f.visibility == Visibility::Public) {
                    add(id, SymbolRole::Constructor, None);
                }
                for f in fields.iter().filter(|f| f.visibility == Visibility::Public) {
                    add(id, SymbolRole::Accessor, Some(&f.name));
                }
            }
            TypeShape::Enum { cases, .. } => {
                for c in cases
                    .iter()
                    .filter(|c| c.constructor_visibility == Visibility::Public)
                {
                    add(id, SymbolRole::Constructor, Some(&c.name));
                }
                add(id, SymbolRole::Accessor, None);
            }
            TypeShape::Union { cases, .. } => {
                for c in cases {
                    if c.constructor_visibility == Visibility::Public
                        && c.fields.iter().all(|f| f.visibility == Visibility::Public)
                    {
                        add(id, SymbolRole::Constructor, Some(&c.name));
                    }
                    add(id, SymbolRole::Accessor, Some(&c.name));
                }
            }
            _ => {
                add(id, SymbolRole::Constructor, None);
                add(id, SymbolRole::Accessor, None);
            }
        }
    }
    let mut codec_roots: BTreeSet<_> = valid.codec_plans().iter().map(|p| p.root).collect();
    for node in &valid.request().graph.nodes {
        if let TypeShape::Codec { value, profile } = node.shape {
            if valid
                .codec_plans()
                .iter()
                .any(|p| p.root == value && p.identity.profile == profile)
            {
                codec_roots.insert(node.id);
            }
        }
    }
    for root in codec_roots {
        for role in [
            SymbolRole::CodecEncode,
            SymbolRole::CodecDecode,
            SymbolRole::CodecSchema,
            SymbolRole::CodecIdentity,
        ] {
            add(root, role, None);
        }
    }
    if keys.len() as u64 > valid.request().limits.steps {
        return Err(failure(RenderRejectCode::Limit, ValidationIssue::Steps));
    }
    Ok(keys.into_iter().collect())
}
