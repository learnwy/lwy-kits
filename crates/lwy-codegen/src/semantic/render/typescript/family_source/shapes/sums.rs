//! Nominal sum recipes keep exact case order, actual wrappers and stored fields.
use crate::semantic::render::typescript::family_source::{model::*, syntax::*};
use crate::semantic::render::typescript::{native_types::*, representation::*, tokens::Tokens};
use crate::semantic::{
    graph::*, render_control::SourceTypeRenderErrorV1, target_resource::SourceTargetWorkV1,
};

fn cases(ty: &NativeType<'_>) -> usize {
    match &ty.source.storage {
        StorageIr::Root(RootPayload::Enum { cases, .. }) => cases.len(),
        StorageIr::Root(RootPayload::Union { cases, .. }) => cases.len(),
        _ => 0,
    }
}
fn fields<'a>(ty: &NativeType<'a>, index: usize) -> (&'a str, &'a [RenderedField]) {
    match &ty.source.storage {
        StorageIr::Root(RootPayload::Enum { cases, .. }) => (&cases[index].name, &[]),
        StorageIr::Root(RootPayload::Union { cases, .. }) => {
            (&cases[index].name, &cases[index].fields)
        }
        _ => unreachable!("sum selection checked before traversal"),
    }
}
pub(in crate::semantic::render::typescript) fn select<'a>(
    tokens: &mut Tokens<'a>,
    ty: &NativeType<'a>,
    types: &'a [NativeType<'a>],
    ports: &NativeNamespaces<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.syntax("(()=>{", owner)?;
    let mut position = 0usize;
    for index in 0..cases(ty) {
        owner.unit()?;
        let (name, fields) = fields(ty, index);
        for field in fields {
            owner.unit()?;
            if field.optional {
                tokens.syntax("const ", owner)?;
                temporary(tokens, position, owner)?;
                tokens.syntax("=binder.absence({type:profile.optionalCases[", owner)?;
                tokens.string(ty.name, owner)?;
                tokens.syntax("][", owner)?;
                tokens.string(name, owner)?;
                tokens.syntax("][", owner)?;
                tokens.string(&field.name, owner)?;
                tokens.syntax("],kind:\"presence\",element:", owner)?;
                representation(tokens, field.ty, types, owner)?;
                tokens.syntax("});if(", owner)?;
                temporary(tokens, position, owner)?;
                tokens.syntax(".kind===\"err\")return ", owner)?;
                temporary(tokens, position, owner)?;
                tokens.syntax(";", owner)?;
            }
            position += 1;
        }
    }
    tokens.syntax("return binder.nominalSum<", owner)?;
    tokens.identifier(ty.name, owner)?;
    tokens.syntax(",readonly [", owner)?;
    for index in 0..cases(ty) {
        owner.unit()?;
        if index != 0 {
            tokens.syntax(",", owner)?;
        }
        field_types(tokens, fields(ty, index).1, types, ports, owner)?;
    }
    tokens.syntax("]>({type:", owner)?;
    source_type(tokens, ty, owner)?;
    tokens.syntax(",wrapper:", owner)?;
    tokens.identifier(ty.wrapper, owner)?;
    tokens.syntax(",cases:[", owner)?;
    position = 0;
    for index in 0..cases(ty) {
        owner.unit()?;
        if index != 0 {
            tokens.syntax(",", owner)?;
        }
        let (name, fields) = fields(ty, index);
        tokens.syntax("{name:", owner)?;
        tokens.string(name, owner)?;
        tokens.syntax(",fields:[", owner)?;
        for (field_index, field) in fields.iter().enumerate() {
            owner.unit()?;
            if field_index != 0 {
                tokens.syntax(",", owner)?;
            }
            if field.optional {
                temporary(tokens, position, owner)?;
                tokens.syntax(".value.representation", owner)?;
            } else {
                representation(tokens, field.ty, types, owner)?;
            }
            position += 1;
        }
        tokens.syntax("]}", owner)?;
    }
    tokens.syntax("]});})()", owner)
}
pub(in crate::semantic::render::typescript) fn optional_profile<'a>(
    tokens: &mut Tokens<'a>,
    input: &FamilyInput<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.syntax("readonly optionalCases:{", owner)?;
    for ty in input.types {
        owner.unit()?;
        let StorageIr::Root(RootPayload::Union { cases, .. }) = &ty.source.storage else {
            continue;
        };
        property(tokens, ty.name, owner)?;
        tokens.syntax("{", owner)?;
        for case in *cases {
            owner.unit()?;
            property(tokens, &case.name, owner)?;
            tokens.syntax("{", owner)?;
            for field in &case.fields {
                owner.unit()?;
                if !field.optional {
                    continue;
                }
                property(tokens, &field.name, owner)?;
                type_ref(tokens, &input.namespaces, owner)?;
                tokens.syntax(";", owner)?;
            }
            tokens.syntax("};", owner)?;
        }
        tokens.syntax("};", owner)?;
    }
    tokens.syntax("};", owner)
}

/// A public case constructor cannot escape its original case or field visibility.
pub(in crate::semantic::render::typescript) fn check_case(
    ty: &NativeType<'_>,
    index: u32,
    operation: &crate::semantic::target_types::TypeOperationV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    use crate::semantic::target_types::TargetVisibilityV1;
    let (name, visibility, fields) = match &ty.source.storage {
        StorageIr::Root(RootPayload::Enum { cases, .. }) => {
            let Some(case) = cases.get(index as usize) else {
                return owner.reject(mismatch());
            };
            (case.name.as_str(), case.constructor_visibility, &[][..])
        }
        StorageIr::Root(RootPayload::Union { cases, .. }) => {
            let Some(case) = cases.get(index as usize) else {
                return owner.reject(mismatch());
            };
            (
                case.name.as_str(),
                case.constructor_visibility,
                case.fields.as_slice(),
            )
        }
        StorageIr::Root(RootPayload::Sum(SumStorage::Outcome { .. })) => {
            let Some((name, _)) = super::builtin_cases::case(&ty.source.storage, index) else {
                return owner.reject(mismatch());
            };
            (name, Visibility::Public, &[][..])
        }
        _ => return owner.reject(mismatch()),
    };
    let Some(member) = &operation.member else {
        return owner.reject(mismatch());
    };
    if !owner
        .compare_bytes(member.as_bytes(), name.as_bytes())?
        .is_eq()
    {
        return owner.reject(mismatch());
    }
    if operation.visibility == TargetVisibilityV1::Public {
        if visibility != Visibility::Public {
            return owner.reject(mismatch());
        }
        for field in fields {
            owner.unit()?;
            if field.visibility != Visibility::Public {
                return owner.reject(mismatch());
            }
        }
    }
    Ok(())
}
