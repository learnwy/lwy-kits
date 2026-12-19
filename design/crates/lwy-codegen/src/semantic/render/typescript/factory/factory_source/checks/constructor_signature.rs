//! Constructor ABI follows the checked storage, independently of both adapter tables.
use super::member_signature::field_type;
use crate::semantic::render::typescript::factory::factory_source::{model::*, syntax::rejected};
use crate::semantic::render::typescript::{
    family_source::FamilyMember as M, native_types::find, representation::*,
};
use crate::semantic::{
    graph::TypeId,
    render_control::SourceTypeRenderErrorV1,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as E},
    target_types::*,
};

fn graph(reference: &TargetTypeRefV1, id: TypeId) -> bool {
    matches!(reference, TargetTypeRefV1::Graph(actual) if *actual == id)
}

pub(in crate::semantic::render::typescript::factory::factory_source) fn check(
    input: &FactoryInput<'_, '_>,
    id: TypeId,
    member: M,
    signature: &ConcreteTargetSignatureV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let parameters = &signature.parameters;
    let ty = find(id, input.families.types, owner)?;
    if matches!(member, M::Underlying) {
        let StorageIr::Root(RootPayload::Newtype { underlying, .. }) = ty.source.storage else {
            return owner.reject(rejected(E::ProjectionMismatch));
        };
        if parameters.len() != 1
            || !graph(&parameters[0].r#type, id)
            || !graph(&signature.returns, underlying)
        {
            return owner.reject(rejected(E::ProjectionMismatch));
        }
        return Ok(());
    }
    if !graph(&signature.returns, id) {
        return owner.reject(rejected(E::ProjectionMismatch));
    }
    match (member, &ty.source.storage) {
        (M::Make, StorageIr::Root(RootPayload::Record { fields, .. })) => {
            fields_check(fields, parameters, input, owner)?;
        }
        (M::Make, StorageIr::Root(RootPayload::Tuple(children))) => {
            if children.len() != parameters.len() {
                return owner.reject(rejected(E::ProjectionMismatch));
            }
            for (child, parameter) in children.iter().zip(parameters) {
                owner.unit()?;
                field_type(&parameter.r#type, *child, false, input, owner)?;
            }
        }
        (M::Make, StorageIr::Root(RootPayload::Newtype { underlying, .. })) => {
            single(parameters, *underlying, input, owner)?;
        }
        (M::Case(index), StorageIr::Root(RootPayload::Enum { cases, .. })) => {
            if cases.get(index as usize).is_none() || !parameters.is_empty() {
                return owner.reject(rejected(E::ProjectionMismatch));
            }
        }
        (M::Case(index), StorageIr::Root(RootPayload::Union { cases, .. })) => {
            let Some(case) = cases.get(index as usize) else {
                return owner.reject(rejected(E::ProjectionMismatch));
            };
            fields_check(&case.fields, parameters, input, owner)?;
        }
        (M::Case(index), StorageIr::Root(RootPayload::Sum(SumStorage::Outcome { .. }))) => {
            let Some((_, payload)) =
                crate::semantic::render::typescript::family_source::builtin_case(
                    &ty.source.storage,
                    index,
                )
            else {
                return owner.reject(rejected(E::ProjectionMismatch));
            };
            if let Some(child) = payload {
                single(parameters, child, input, owner)?;
            } else if !parameters.is_empty() {
                return owner.reject(rejected(E::ProjectionMismatch));
            }
        }
        (M::Empty, _) => {
            if !parameters.is_empty() {
                return owner.reject(rejected(E::ProjectionMismatch));
            }
        }
        (
            M::Present,
            StorageIr::Root(RootPayload::Sum(
                SumStorage::Option { value }
                | SumStorage::Nullable { value }
                | SumStorage::Presence { value },
            )),
        )
        | (M::Ok, StorageIr::Root(RootPayload::Sum(SumStorage::Result { value, .. }))) => {
            single(parameters, *value, input, owner)?;
        }
        (M::Err, StorageIr::Root(RootPayload::Sum(SumStorage::Result { error, .. }))) => {
            single(parameters, *error, input, owner)?;
        }
        // Collection inputs use a finite host view rather than one graph child.
        // This branch checks their common graph-root return association only.
        (M::Make, StorageIr::Root(RootPayload::List(_) | RootPayload::Array { .. })) => {}
        _ => return owner.reject(rejected(E::ProjectionMismatch)),
    }
    Ok(())
}

fn fields_check(
    fields: &[crate::semantic::graph::RenderedField],
    parameters: &[TargetParameterV1],
    input: &FactoryInput<'_, '_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    if fields.len() != parameters.len() {
        return owner.reject(rejected(E::ProjectionMismatch));
    }
    for (field, parameter) in fields.iter().zip(parameters) {
        owner.unit()?;
        field_type(&parameter.r#type, field.ty, field.optional, input, owner)?;
    }
    Ok(())
}

fn single(
    parameters: &[TargetParameterV1],
    child: TypeId,
    input: &FactoryInput<'_, '_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let [parameter] = parameters else {
        return owner.reject(rejected(E::ProjectionMismatch));
    };
    field_type(&parameter.r#type, child, false, input, owner)
}
