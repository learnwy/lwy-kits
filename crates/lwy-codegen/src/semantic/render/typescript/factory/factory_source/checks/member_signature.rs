//! A family port's receiver/result relation is independent of expected link metadata.
use crate::semantic::render::typescript::factory::factory_source::{model::*, syntax::rejected};
use crate::semantic::render::typescript::{family_source::FamilyMember as M, representation::*};
use crate::semantic::{
    graph::{Ownership, ReturnOwnership, ScalarKind, TypeId},
    render_control::SourceTypeRenderErrorV1,
    target_resource::{
        DefinitionBodyV1, ProjectedTypeShapeV1, SourceTargetWorkV1, TargetResourceReadErrorV1 as E,
    },
    target_types::*,
};

pub(in crate::semantic::render::typescript::factory::factory_source) fn check(
    input: &FactoryInput<'_, '_>,
    id: TypeId,
    member: M,
    operation: &TypeOperationV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let signature = &operation.signature;
    if signature.context != TargetContextV1::Call
        || signature.convention != TargetConventionV1::Leaf
        || signature.return_ownership != ReturnOwnership::Value
    {
        return owner.reject(rejected(E::ProjectionMismatch));
    }
    let graph = |reference: &TargetTypeRefV1, expected: TypeId| matches!(reference, TargetTypeRefV1::Graph(actual) if *actual == expected);
    let parameters = &signature.parameters;
    match member {
        M::Clone => {
            if parameters.len() != 1
                || !graph(&parameters[0].r#type, id)
                || parameters[0].ownership != Ownership::Borrow
                || !graph(&signature.returns, id)
            {
                return owner.reject(rejected(E::ProjectionMismatch));
            }
        }
        M::Release => {
            if parameters.len() != 1
                || !graph(&parameters[0].r#type, id)
                || parameters[0].ownership != Ownership::Own
            {
                return owner.reject(rejected(E::ProjectionMismatch));
            }
            super::unit::check(&signature.returns, input, owner)?;
        }
        M::Equal => {
            if parameters.len() != 2
                || !graph(&parameters[0].r#type, id)
                || !graph(&parameters[1].r#type, id)
            {
                return owner.reject(rejected(E::ProjectionMismatch));
            }
            scalar(&signature.returns, ScalarKind::Bool, input, owner)?;
        }
        M::Validate => {
            let ty = crate::semantic::render::typescript::native_types::find(
                id,
                input.families.types,
                owner,
            )?;
            if !crate::semantic::render::typescript::family_source::supports_validation(
                &ty.source.storage,
            ) {
                return owner.reject(rejected(E::ProjectionMismatch));
            }
            if parameters.len() != 1
                || !graph(&parameters[0].r#type, id)
                || parameters[0].ownership != Ownership::Borrow
            {
                return owner.reject(rejected(E::ProjectionMismatch));
            }
            scalar(&signature.returns, ScalarKind::Bool, input, owner)?;
        }
        M::Hash => {
            if parameters.len() != 2 || !graph(&parameters[0].r#type, id) {
                return owner.reject(rejected(E::ProjectionMismatch));
            }
            super::unit::check(&signature.returns, input, owner)?;
        }
        M::Field(index) | M::Update(index) => {
            let ty = crate::semantic::render::typescript::native_types::find(
                id,
                input.families.types,
                owner,
            )?;
            let expected = match &ty.source.storage {
                StorageIr::Root(RootPayload::Record { fields, .. }) => fields
                    .get(index as usize)
                    .map(|field| (field.ty, field.optional)),
                StorageIr::Root(RootPayload::Tuple(children)) => {
                    children.get(index as usize).map(|child| (*child, false))
                }
                _ => None,
            };
            let Some((field, optional)) = expected else {
                return owner.reject(rejected(E::ProjectionMismatch));
            };
            let count = if matches!(member, M::Update(_)) { 2 } else { 1 };
            if parameters.len() != count || !graph(&parameters[0].r#type, id) {
                return owner.reject(rejected(E::ProjectionMismatch));
            }
            if count == 2 {
                if !graph(&signature.returns, id) {
                    return owner.reject(rejected(E::ProjectionMismatch));
                }
                field_type(&parameters[1].r#type, field, optional, input, owner)?;
            } else {
                field_type(&signature.returns, field, optional, input, owner)?;
            }
        }
        M::Make | M::Case(_) | M::Underlying | M::Empty | M::Present | M::Ok | M::Err => {
            super::constructor_signature::check(input, id, member, signature, owner)?;
        }
        // The native path owns these signatures and their real conversion issuers.
        // A raw family callback cannot substitute for that independently derived plan.
        M::Compare | M::Debug | M::Project | M::Tag => {
            return owner.reject(rejected(E::ProjectionMismatch));
        }
    }
    owner.poll()
}
fn scalar(
    reference: &TargetTypeRefV1,
    kind: ScalarKind,
    input: &FactoryInput<'_, '_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let valid = match reference {
        TargetTypeRefV1::Graph(id) => {
            let ty = crate::semantic::render::typescript::native_types::find(
                *id,
                input.families.types,
                owner,
            )?;
            matches!(
                (&ty.source.storage, kind),
                (StorageIr::Scalar(ScalarStorage::Boolean), ScalarKind::Bool)
            )
        }
        TargetTypeRefV1::Library { .. } => {
            let Some(types) = input.prepared_types else {
                return owner.reject(rejected(E::MissingReference));
            };
            matches!(&types.definition_with_work(reference, owner)?.body, DefinitionBodyV1::LibraryInstance { shape: ProjectedTypeShapeV1::Scalar(actual), .. } if *actual == kind)
        }
    };
    if !valid {
        return owner.reject(rejected(E::ProjectionMismatch));
    }
    Ok(())
}
pub(in crate::semantic::render::typescript::factory::factory_source) fn field_type(
    reference: &TargetTypeRefV1,
    child: TypeId,
    optional: bool,
    input: &FactoryInput<'_, '_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    if !optional {
        if matches!(reference, TargetTypeRefV1::Graph(actual) if *actual == child) {
            return Ok(());
        }
        return owner.reject(rejected(E::ProjectionMismatch));
    }
    match reference {
        TargetTypeRefV1::Graph(id) => {
            let ty = crate::semantic::render::typescript::native_types::find(
                *id,
                input.families.types,
                owner,
            )?;
            if matches!(&ty.source.storage, StorageIr::Root(RootPayload::Sum(SumStorage::Presence { value })) if *value == child)
            {
                return Ok(());
            }
        }
        TargetTypeRefV1::Library { .. } => {
            let Some(types) = input.prepared_types else {
                return owner.reject(rejected(E::MissingReference));
            };
            let definition = types.definition_with_work(reference, owner)?;
            if let DefinitionBodyV1::LibraryInstance {
                shape: ProjectedTypeShapeV1::Presence(value),
                ..
            } = &definition.body
            {
                if matches!(types.definition_by_id_with_work(*value, owner)?.body, DefinitionBodyV1::RequestNode { type_id } if type_id == child)
                {
                    return Ok(());
                }
            }
        }
    }
    owner.reject(rejected(E::ProjectionMismatch))
}
