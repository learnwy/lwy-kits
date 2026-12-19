use crate::semantic::render::rust::{names, package, representation as rep};
use crate::semantic::{
    graph::*,
    request::*,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
    target_types::*,
    validate::*,
};

pub(super) fn rejected(error: E) -> RenderRejected {
    RenderRejected { code: if error == E::Limit { RenderRejectCode::Limit } else { RenderRejectCode::ContractMismatch }, issue: ValidationIssue::Kind,
        diagnostics: vec![RenderDiagnostic { code: "render.rust.ordinary_contract".into(), severity: Severity::Error, message: "The selected request requires an unavailable Rust shape, operation or package contract".into(), origin: None, related: vec![] }] }
}
pub(super) fn validate(
    r: &TypeEmissionRequest,
    o: &TargetRenderOptionsV1,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if r.dialect != Dialect::Rust
        || !r.native_exports.is_empty()
        || !r.codecs.is_empty()
        || !r.graph.aliases.is_empty()
        || !o.layouts.is_empty()
        || !o.opaque.is_empty()
        || !o.bindings.is_empty()
    {
        return Err(E::HelperMismatch);
    }
    package::validate(&o.package, k)?;
    for m in &r.module_names {
        k.unit()?;
        if m.target.len() != 1 || !k.equal(&m.target[0], &o.package.package.public_entry)? {
            return Err(E::ProjectionMismatch);
        }
    }
    rep::scalar(r, ScalarKind::Unit, k)?;
    rep::scalar(r, ScalarKind::Bool, k)?;
    for n in &r.graph.nodes {
        k.unit()?;
        for derive in &n.derives {
            k.unit()?;
            if rep::identity(&n.shape).is_none()
                || !matches!(derive.protocol.as_str(), "Eq" | "Hash" | "Ord")
            {
                return Err(E::HelperMismatch);
            }
        }
        names::checked(&names::ty(n.id, k)?, o.package.symbol_limit, k)?;
        match &n.shape {
            TypeShape::Scalar(s) => {
                rep::scalar_kind(*s)?;
            }
            TypeShape::Nullable(child) => {
                if matches!(
                    rep::node(r, *child, k)?.shape,
                    TypeShape::Nullable(_) | TypeShape::Scalar(ScalarKind::Json)
                ) {
                    return Err(E::GraphInvalid);
                }
            }
            TypeShape::Range(item) => {
                rep::range_integer(r, *item, k)?;
            }
            TypeShape::Set(_)
            | TypeShape::Map { .. }
            | TypeShape::Callable(_)
            | TypeShape::Tuple(_)
            | TypeShape::Array { .. }
            | TypeShape::Result { .. }
            | TypeShape::Outcome { .. }
            | TypeShape::Option(_)
            | TypeShape::List(_)
            | TypeShape::Presence(_)
            | TypeShape::Enum { .. }
            | TypeShape::Newtype { .. } => {}
            TypeShape::Record { fields, .. } => {
                for f in fields {
                    rep::field_reference(r, f, k)?;
                }
            }
            TypeShape::Union { cases, .. } => {
                for c in cases {
                    k.unit()?;
                    for field in &c.fields {
                        rep::field_reference(r, field, k)?;
                    }
                }
            }
            _ => return Err(E::HelperMismatch),
        }
    }
    Ok(())
}
