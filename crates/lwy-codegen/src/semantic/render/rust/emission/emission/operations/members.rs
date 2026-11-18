//! Actual nominal member operation metadata, independent of its declaration writer.
use super::*;

pub(super) fn field(
    r: &TypeEmissionRequest,
    o: &TargetRenderOptionsV1,
    n: &TypeNode,
    f: &RenderedField,
    member: &str,
    index: usize,
    union_field: Option<usize>,
    path: &str,
    out: &mut Output,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let target = out.target(
        o,
        &if let Some(field) = union_field {
            crate::semantic::render::rust::nominal::union::projection(n.id, index, field, k)?
        } else {
            names::operation(n.id, "project", Some(index), k)?
        },
        path,
        false,
        k,
    )?;
    let returns = rep::field_reference(r, f, k)?;
    out.symbol(n.id, SymbolRole::Accessor, Some(member), &target, k)?;
    out.operation(
        n.id,
        ValueOperationRoleV1::Project,
        Some(member),
        target,
        &[(n.id, Ownership::Borrow)],
        returns,
        rep::stored(rep::node(r, returns, k)?),
        TargetContextV1::None,
        k,
    )?;
    if f.visibility == Visibility::Private {
        out.operations
            .last_mut()
            .ok_or(E::MissingReference)?
            .visibility = TargetVisibilityV1::CompilerPrivate;
    }
    Ok(())
}
pub(super) fn matches(
    r: &TypeEmissionRequest,
    o: &TargetRenderOptionsV1,
    n: &TypeNode,
    member: &str,
    index: usize,
    path: &str,
    out: &mut Output,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let target = out.target(
        o,
        &names::operation(n.id, "match", Some(index), k)?,
        path,
        false,
        k,
    )?;
    out.operation(
        n.id,
        ValueOperationRoleV1::MatchView,
        Some(member),
        target,
        &[(n.id, Ownership::Borrow)],
        rep::scalar(r, ScalarKind::Bool, k)?,
        false,
        TargetContextV1::None,
        k,
    )
}
