//! Operation visibility comes from its original nominal member, never a wire name.
use crate::semantic::{
    graph::*,
    request::TypeEmissionRequest,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
    target_types::*,
};

pub(in crate::semantic::render::typescript::package) fn operation(
    request: &TypeEmissionRequest,
    type_id: TypeId,
    role: ValueOperationRoleV1,
    member: Option<&str>,
    k: &mut Kernel<'_, '_>,
) -> Result<TargetVisibilityV1, E> {
    use TargetVisibilityV1::{CompilerPrivate, OwnerModule, Public};
    use ValueOperationRoleV1 as R;
    let node = k
        .find(&request.graph.nodes, &type_id, |node| &node.id)?
        .ok_or(E::MissingReference)?;
    if role == R::HashInternal || matches!(node.shape, TypeShape::RuntimeToken { .. }) {
        return Ok(CompilerPrivate);
    }
    match (&node.shape, role) {
        (TypeShape::Newtype { .. }, R::Make | R::Project) => return Ok(OwnerModule),
        (TypeShape::Record { fields, .. }, R::Make) => {
            for field in fields {
                k.unit()?;
                if field.visibility == Visibility::Private {
                    return Ok(OwnerModule);
                }
            }
        }
        (TypeShape::Record { fields, .. }, R::Project | R::Update) => {
            let member = member.ok_or(E::MissingReference)?;
            for field in fields {
                k.unit()?;
                if k.compare_bytes(member.as_bytes(), field.name.as_bytes())?
                    .is_eq()
                {
                    return Ok(if field.visibility == Visibility::Private {
                        OwnerModule
                    } else {
                        Public
                    });
                }
            }
            return Err(E::MissingReference);
        }
        (TypeShape::Enum { cases, .. }, R::CaseMake) => {
            let member = member.ok_or(E::MissingReference)?;
            for case in cases {
                k.unit()?;
                if k.compare_bytes(member.as_bytes(), case.name.as_bytes())?
                    .is_eq()
                {
                    return Ok(if case.constructor_visibility == Visibility::Private {
                        OwnerModule
                    } else {
                        Public
                    });
                }
            }
            return Err(E::MissingReference);
        }
        (TypeShape::Union { cases, .. }, R::CaseMake) => {
            let member = member.ok_or(E::MissingReference)?;
            for case in cases {
                k.unit()?;
                if !k
                    .compare_bytes(member.as_bytes(), case.name.as_bytes())?
                    .is_eq()
                {
                    continue;
                }
                if case.constructor_visibility == Visibility::Private {
                    return Ok(OwnerModule);
                }
                for field in &case.fields {
                    k.unit()?;
                    if field.visibility == Visibility::Private {
                        return Ok(OwnerModule);
                    }
                }
                return Ok(Public);
            }
            return Err(E::MissingReference);
        }
        _ => {}
    }
    Ok(Public)
}

#[cfg(test)]
mod tests;
