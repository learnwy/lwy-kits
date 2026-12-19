//! Unit adaptation checks the real semantic result, including admitted support types.
use crate::semantic::render::typescript::factory::factory_source::{
    model::FactoryInput, syntax::rejected,
};
use crate::semantic::render::typescript::{
    native_types::find,
    representation::{ScalarStorage, StorageIr},
};
use crate::semantic::{
    graph::{ReturnOwnership, ScalarKind},
    render_control::SourceTypeRenderErrorV1,
    target_resource::{
        DefinitionBodyV1, ResourceTypeShapeV1, SourceTargetWorkV1, TargetResourceReadErrorV1 as E,
    },
    target_types::*,
};

pub(in crate::semantic::render::typescript::factory::factory_source) fn constructor(
    operation: &TypeOperationV1,
    input: &FactoryInput<'_, '_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let signature = &operation.signature;
    if operation.role != ValueOperationRoleV1::Make
        || operation.member.is_some()
        || !signature.parameters.is_empty()
        || signature.context != TargetContextV1::Call
        || signature.convention != TargetConventionV1::Leaf
        || signature.return_ownership != ReturnOwnership::Value
        || !matches!(signature.returns, TargetTypeRefV1::Graph(id) if id == operation.type_id)
    {
        return owner.reject(rejected(E::ProjectionMismatch));
    }
    check(&signature.returns, input, owner)
}

pub(in crate::semantic::render::typescript::factory::factory_source) fn check(
    reference: &TargetTypeRefV1,
    input: &FactoryInput<'_, '_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    if let TargetTypeRefV1::Graph(id) = reference {
        let ty = find(*id, input.families.types, owner)?;
        if matches!(
            ty.source.storage,
            StorageIr::Scalar(ScalarStorage::UnitToken)
        ) {
            return Ok(());
        }
        return owner.reject(rejected(E::ProjectionMismatch));
    }
    let Some(prepared) = input.prepared_types else {
        return owner.reject(rejected(E::MissingReference));
    };
    let definition = prepared.definition_with_work(reference, owner)?;
    owner.unit()?;
    match &definition.body {
        DefinitionBodyV1::LibraryInstance {
            shape: ResourceTypeShapeV1::Scalar(ScalarKind::Unit),
            ..
        } => Ok(()),
        DefinitionBodyV1::LibraryInstance {
            shape: ResourceTypeShapeV1::Tuple(elements),
            ..
        } if elements.is_empty() => Ok(()),
        _ => owner.reject(rejected(E::ProjectionMismatch)),
    }
}
