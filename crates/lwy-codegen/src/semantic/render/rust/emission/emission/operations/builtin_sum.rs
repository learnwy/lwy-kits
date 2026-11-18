use super::*;
use crate::semantic::render::rust::emission::builtin_sum::{cases, stem};

pub(super) fn plan(
    r: &TypeEmissionRequest,
    o: &TargetRenderOptionsV1,
    node: &TypeNode,
    path: &str,
    out: &mut Output,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    cases(&node.shape, |case| {
        use ValueOperationRoleV1 as Role;
        let mut emit =
            |role, parameters: &[(TypeId, Ownership)], returns, owned, k: &mut Kernel<'_, '_>| {
                let name = names::operation(node.id, stem(role)?, Some(case.tag as usize), k)?;
                let target = out.target(o, &name, path, false, k)?;
                out.operation(
                    node.id,
                    role,
                    Some(case.member),
                    target,
                    parameters,
                    returns,
                    owned,
                    TargetContextV1::None,
                    k,
                )?;
                let operation = out.operations.last_mut().ok_or(E::MissingReference)?;
                operation.visibility = TargetVisibilityV1::CompilerPrivate;
                Ok(())
            };
        let payload = case
            .payload
            .map(|(ty, _)| {
                let stored = rep::stored(rep::node(r, ty, k)?);
                Ok::<_, E>((
                    ty,
                    if stored {
                        Ownership::Borrow
                    } else {
                        Ownership::Value
                    },
                ))
            })
            .transpose()?;
        let bool_ty = rep::scalar(r, ScalarKind::Bool, k)?;
        emit(Role::CaseMake, payload.as_slice(), node.id, true, k)?;
        emit(
            Role::MatchView,
            &[(node.id, Ownership::Borrow)],
            bool_ty,
            false,
            k,
        )?;
        if let Some((ty, own)) = payload {
            emit(
                Role::Project,
                &[(node.id, Ownership::Borrow)],
                ty,
                own == Ownership::Borrow,
                k,
            )?;
        }
        Ok(())
    })
}
