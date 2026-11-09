use super::*;

pub(super) fn plan(
    nominal: &[crate::semantic::render::rust::RustConstructionV1],
    out: &mut Output,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    for frame in nominal {
        k.unit()?;
        let role = if frame.member.is_some() {
            ValueOperationRoleV1::CaseMake
        } else {
            ValueOperationRoleV1::Make
        };
        let mut registered = false;
        for existing in &out.operations {
            k.unit()?;
            if existing.type_id == frame.ty
                && existing.role == role
                && k.equal(&existing.member, &frame.member)?
            {
                registered = true;
                break;
            }
        }
        if registered {
            continue;
        }
        k.admit_items(frame.stages.len() as u64)?;
        let mut parameters = Vec::new();
        parameters
            .try_reserve_exact(frame.stages.len())
            .map_err(|_| E::Limit)?;
        for stage in &frame.stages {
            k.unit()?;
            parameters.push((
                stage.stored,
                if stage.borrowed {
                    Ownership::Borrow
                } else {
                    Ownership::Value
                },
            ));
        }
        out.operation(
            frame.ty,
            role,
            frame.member.as_deref(),
            k.copy(&frame.finish.0)?,
            &parameters,
            frame.ty,
            true,
            TargetContextV1::Call,
            k,
        )?;
        let operation = out.operations.last_mut().ok_or(E::MissingReference)?;
        operation.visibility = TargetVisibilityV1::CompilerPrivate;
        operation.signature.convention = TargetConventionV1::RuntimeIntrinsic;
    }
    Ok(())
}
