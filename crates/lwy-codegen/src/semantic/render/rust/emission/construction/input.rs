//! Physical public-value ingress belongs to the actual Rust declaration writer.
use crate::semantic::render::rust::{names, representation as rep, text::Text};
use crate::semantic::{
    graph::*,
    request::TypeEmissionRequest,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};

pub(super) fn borrowed(
    r: &TypeEmissionRequest,
    id: TypeId,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    Ok(rep::stored(rep::node(r, id, k)?))
}
pub(in crate::semantic::render::rust) fn parameter(
    r: &TypeEmissionRequest,
    id: TypeId,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    let borrow = borrowed(r, id, k)?;
    if borrow {
        out.push("&", k)?;
    }
    out.push(&names::ty(id, k)?, k)?;
    Ok(borrow)
}
/// Bind `root` to the actual typed SDK root, and report whether it owns a temporary.
pub(super) fn root(
    r: &TypeEmissionRequest,
    id: TypeId,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    let node = rep::node(r, id, k)?;
    if rep::identity(&node.shape).is_some() {
        out.push("let root = value.as_core();\n", k)?;
        return Ok(false);
    }
    if rep::stored(node) {
        out.push("let root = value;\n", k)?;
        return Ok(false);
    }
    let method = match node.shape {
        TypeShape::Scalar(ScalarKind::Bool) => "boolean",
        TypeShape::Scalar(ScalarKind::UInt64) => "integer",
        TypeShape::Scalar(ScalarKind::Unit) | TypeShape::Tuple(_) => "unit",
        _ => return Err(E::HelperMismatch),
    };
    out.push("let root = match store.", k)?;
    out.push(method, k)?;
    out.push("(work, &entries.definitions.s", k)?;
    out.unsigned(u64::from(id.0), k)?;
    if method != "unit" {
        out.push(", value", k)?;
    } else {
        out.push(")", k)?;
        out.push(" { Call::Completed(Ok(v)) => v, Call::Completed(Err(e)) => { self.args.fail(); return Call::Completed(Err(e)); }, Call::Halted(s) => { self.args.fail(); return Call::Halted(s); } }; let _ = value;\n", k)?;
        return Ok(true);
    }
    out.push(") { Call::Completed(Ok(v)) => v, Call::Completed(Err(e)) => { self.args.fail(); return Call::Completed(Err(e)); }, Call::Halted(s) => { self.args.fail(); return Call::Halted(s); } };\n", k)?;
    Ok(true)
}
pub(super) fn release(temporary: bool, out: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    if temporary {
        out.push("root.release();\n", k)?;
    }
    Ok(())
}
