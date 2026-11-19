//! Generated selection calls genuine public binder families in dependency order.
use crate::semantic::render::typescript::{
    native_types::*, representation::*, text::TypeScriptTokenV1 as T, tokens::Tokens,
};
use crate::semantic::target_types::{TargetVisibilityV1, TypeOperationV1, ValueOperationRoleV1};
use crate::semantic::{
    graph::*, render_control::SourceTypeRenderErrorV1, target_resource::SourceTargetWorkV1,
};

use crate::semantic::render::typescript::family_source::model::*;
/// Equal storage types do not permit swapping two semantic operations or fields.
pub(in crate::semantic::render::typescript) fn check_operation(
    input: &FamilyInput<'_>,
    id: TypeId,
    member: FamilyMember,
    operation: &TypeOperationV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    owner.unit()?;
    if id != operation.type_id {
        return owner.reject(mismatch());
    }
    let ty = find(id, input.types, owner)?;
    super::builtin_cases::check(
        &ty.source.storage,
        member,
        operation.member.as_deref(),
        owner,
    )?;
    if operation.visibility == TargetVisibilityV1::Public && matches!(member, FamilyMember::Make) {
        match &ty.source.storage {
            StorageIr::Root(RootPayload::Newtype { .. }) => return owner.reject(mismatch()),
            StorageIr::Root(RootPayload::Record { fields, .. }) => {
                for field in *fields {
                    owner.unit()?;
                    if field.visibility != Visibility::Public {
                        return owner.reject(mismatch());
                    }
                }
            }
            _ => {}
        }
    }
    if matches!(member, FamilyMember::Hash) && operation.visibility == TargetVisibilityV1::Public {
        return owner.reject(mismatch());
    }
    if let FamilyMember::Case(index) = member {
        super::sums::check_case(ty, index, operation, owner)?;
    }
    let expected = match member {
        FamilyMember::Make => ValueOperationRoleV1::Make,
        FamilyMember::Clone => ValueOperationRoleV1::Clone,
        FamilyMember::Release => ValueOperationRoleV1::Release,
        FamilyMember::Field(_)
        | FamilyMember::Underlying
        | FamilyMember::Project
        | FamilyMember::Tag => ValueOperationRoleV1::Project,
        FamilyMember::Update(_) => ValueOperationRoleV1::Update,
        FamilyMember::Equal => ValueOperationRoleV1::Equal,
        FamilyMember::Compare => ValueOperationRoleV1::Compare,
        FamilyMember::Hash => ValueOperationRoleV1::HashInternal,
        FamilyMember::Debug => ValueOperationRoleV1::Debug,
        FamilyMember::Case(_) => ValueOperationRoleV1::CaseMake,
        FamilyMember::Validate => ValueOperationRoleV1::Validate,
        FamilyMember::Empty | FamilyMember::Present | FamilyMember::Ok | FamilyMember::Err => {
            ValueOperationRoleV1::CaseMake
        }
    };
    if operation.role != expected {
        return owner.reject(mismatch());
    }
    if let FamilyMember::Field(index) | FamilyMember::Update(index) = member {
        if let StorageIr::Root(RootPayload::Tuple(children)) = &ty.source.storage {
            if index as usize >= children.len() {
                return owner.reject(mismatch());
            }
            let expected = owner.with_wire(
                owner.request(),
                |k| {
                    crate::semantic::render::typescript::operation_plan::tuple_member(
                        index as usize,
                        k,
                    )
                },
                |_| mismatch(),
            )?;
            let Some(actual) = &operation.member else {
                return owner.reject(mismatch());
            };
            if !owner
                .compare_bytes(actual.as_bytes(), expected.as_bytes())?
                .is_eq()
            {
                return owner.reject(mismatch());
            }
        }
        if let StorageIr::Root(RootPayload::Record { fields, .. }) = &ty.source.storage {
            let Some(field) = fields.get(index as usize) else {
                return owner.reject(mismatch());
            };
            if operation.visibility == TargetVisibilityV1::Public
                && field.visibility != Visibility::Public
            {
                return owner.reject(mismatch());
            }
            let Some(actual) = &operation.member else {
                return owner.reject(mismatch());
            };
            if !owner
                .compare_bytes(actual.as_bytes(), field.name.as_bytes())?
                .is_eq()
            {
                return owner.reject(mismatch());
            }
        }
    }
    Ok(())
}

/// Select fixed members, never a runtime opcode or unchecked property name.
pub(in crate::semantic::render::typescript) fn helper<'a>(
    tokens: &mut Tokens<'a>,
    input: &FamilyInput<'a>,
    id: TypeId,
    member: FamilyMember,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<bool, SourceTypeRenderErrorV1> {
    let ty = find(id, input.types, owner)?;
    if matches!(
        member,
        FamilyMember::Equal | FamilyMember::Compare | FamilyMember::Hash | FamilyMember::Debug
    ) {
        return super::protocols::helper(tokens, input, ty, member, owner);
    }
    if let FamilyMember::Case(index) = member {
        tokens.syntax("(()=>{const selectedCase=", owner)?;
        tokens.identifier(ty.binding, owner)?;
        tokens.syntax(".value.case(", owner)?;
        tokens.push(T::Unsigned(u64::from(index)), owner)?;
        tokens.syntax(
            ");if(selectedCase.kind===\"err\")return selectedCase;return ",
            owner,
        )?;
        qualified(tokens, input.namespaces.values, "ok", owner)?;
        tokens.syntax("(selectedCase.value.make);})()", owner)?;
        return Ok(true);
    }
    let root = &ty.source.storage;
    let available = match member {
        FamilyMember::Make => matches!(
            root,
            StorageIr::Root(
                RootPayload::Record { .. }
                    | RootPayload::Newtype { .. }
                    | RootPayload::Tuple(_)
                    | RootPayload::List(_)
                    | RootPayload::Array { .. }
            )
        ),
        FamilyMember::Clone | FamilyMember::Release => matches!(
            root,
            StorageIr::Scalar(
                ScalarStorage::LimbRoot
                    | ScalarStorage::DecimalRoot
                    | ScalarStorage::Utf8Root
                    | ScalarStorage::OctetRoot
                    | ScalarStorage::RegexRoot
                    | ScalarStorage::JsonRoot
            ) | StorageIr::Root(
                RootPayload::Record { .. }
                    | RootPayload::Newtype { .. }
                    | RootPayload::Tuple(_)
                    | RootPayload::List(_)
                    | RootPayload::Array { .. }
                    | RootPayload::Map { .. }
                    | RootPayload::Set(_)
                    | RootPayload::Enum { .. }
                    | RootPayload::Union { .. }
                    | RootPayload::Sum(
                        SumStorage::Option { .. }
                            | SumStorage::Nullable { .. }
                            | SumStorage::Presence { .. }
                            | SumStorage::Result { .. }
                            | SumStorage::Outcome { .. }
                    )
            )
        ),
        FamilyMember::Field(index) => match root {
            StorageIr::Root(RootPayload::Record { fields, .. }) => (index as usize) < fields.len(),
            StorageIr::Root(RootPayload::Tuple(children)) => (index as usize) < children.len(),
            _ => false,
        },
        FamilyMember::Update(index) => match root {
            StorageIr::Root(RootPayload::Record { fields, .. }) => (index as usize) < fields.len(),
            _ => false,
        },
        FamilyMember::Underlying => matches!(root, StorageIr::Root(RootPayload::Newtype { .. })),
        FamilyMember::Empty => matches!(
            root,
            StorageIr::Root(
                RootPayload::List(_)
                    | RootPayload::Map { .. }
                    | RootPayload::Set(_)
                    | RootPayload::Sum(
                        SumStorage::Option { .. }
                            | SumStorage::Nullable { .. }
                            | SumStorage::Presence { .. }
                    )
            )
        ),
        FamilyMember::Present => matches!(
            root,
            StorageIr::Root(RootPayload::Sum(
                SumStorage::Option { .. }
                    | SumStorage::Nullable { .. }
                    | SumStorage::Presence { .. }
            ))
        ),
        FamilyMember::Ok | FamilyMember::Err => matches!(
            root,
            StorageIr::Root(RootPayload::Sum(SumStorage::Result { .. }))
        ),
        FamilyMember::Project => matches!(
            root,
            StorageIr::Root(RootPayload::Sum(
                SumStorage::Option { .. }
                    | SumStorage::Nullable { .. }
                    | SumStorage::Presence { .. }
                    | SumStorage::Result { .. }
            ))
        ),
        FamilyMember::Validate => supports_validation(root),
        FamilyMember::Tag => matches!(
            root,
            StorageIr::Root(RootPayload::Enum { .. } | RootPayload::Union { .. })
        ),
        FamilyMember::Equal
        | FamilyMember::Compare
        | FamilyMember::Hash
        | FamilyMember::Debug
        | FamilyMember::Case(_) => unreachable!("handled typed selection"),
    };
    if !available {
        return owner.reject(mismatch());
    }
    tokens.identifier(ty.binding, owner)?;
    tokens.syntax(".value.", owner)?;
    let (name, call, index) = match member {
        FamilyMember::Make => ("make", false, None),
        FamilyMember::Clone => ("clone", false, None),
        FamilyMember::Release => ("release", false, None),
        FamilyMember::Field(index) => ("field", true, Some(index)),
        FamilyMember::Update(index) => ("update", true, Some(index)),
        FamilyMember::Underlying => ("underlying", false, None),
        FamilyMember::Empty => ("empty", false, None),
        FamilyMember::Present => ("present", false, None),
        FamilyMember::Ok => ("ok", false, None),
        FamilyMember::Err => ("err", false, None),
        FamilyMember::Project => ("project", false, None),
        FamilyMember::Equal => ("equal", true, None),
        FamilyMember::Compare => ("compare", true, None),
        FamilyMember::Tag => ("tag", false, None),
        FamilyMember::Hash | FamilyMember::Debug | FamilyMember::Case(_) => {
            unreachable!("handled typed selection")
        }
        FamilyMember::Validate => ("validate", false, None),
    };
    tokens.identifier(name, owner)?;
    if call {
        tokens.syntax("(", owner)?;
        if let Some(index) = index {
            tokens.push(T::Unsigned(u64::from(index)), owner)?;
        }
        tokens.syntax(")", owner)?;
    }
    Ok(call)
}

/// Only concrete RootBindings families expose the Boolean validate port.
pub(in crate::semantic::render::typescript) fn supports_validation(
    storage: &StorageIr<'_>,
) -> bool {
    matches!(
        storage,
        StorageIr::Root(
            RootPayload::Tuple(_)
                | RootPayload::List(_)
                | RootPayload::Array { .. }
                | RootPayload::Map { .. }
                | RootPayload::Set(_)
                | RootPayload::Sum(
                    SumStorage::Option { .. }
                        | SumStorage::Nullable { .. }
                        | SumStorage::Presence { .. }
                        | SumStorage::Result { .. }
                )
        )
    )
}
