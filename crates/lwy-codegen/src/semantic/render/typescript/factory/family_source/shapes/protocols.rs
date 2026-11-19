//! Protocol selection uses genuine Store, private hash and nominal Debug owners.
use crate::semantic::render::typescript::family_source::{model::*, syntax::*};
use crate::semantic::render::typescript::{native_types::*, representation::*, tokens::Tokens};
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1, target_resource::SourceTargetWorkV1,
};

pub(in crate::semantic::render::typescript) fn helper<'a>(
    tokens: &mut Tokens<'a>,
    input: &FamilyInput<'a>,
    ty: &NativeType<'a>,
    member: FamilyMember,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<bool, SourceTypeRenderErrorV1> {
    tokens.syntax("(()=>{const protocol=binder.protocol(", owner)?;
    selected_representation(tokens, ty, owner)?;
    tokens.syntax(");if(protocol.kind===\"err\")return protocol;", owner)?;
    if matches!(member, FamilyMember::Debug) {
        debug_grants(tokens, input, owner)?;
        tokens.syntax("return protocol.value.debug({nominals:[", owner)?;
        debug_list(tokens, input, owner)?;
        tokens.syntax("]});})()", owner)?;
    } else {
        tokens.syntax("return protocol.value.", owner)?;
        tokens.syntax(
            match member {
                FamilyMember::Equal => "equal",
                FamilyMember::Compare => "compare",
                FamilyMember::Hash => "hashContribution",
                _ => return owner.reject(mismatch()),
            },
            owner,
        )?;
        tokens.syntax("();})()", owner)?;
    }
    Ok(true)
}

fn debug_name<'a>(ty: &NativeType<'a>) -> Option<&'a str> {
    match &ty.source.storage {
        StorageIr::Root(
            RootPayload::Record { identity, .. }
            | RootPayload::Newtype { identity, .. }
            | RootPayload::Enum { identity, .. }
            | RootPayload::Union { identity, .. },
        ) => identity
            .declaration
            .declaration_path
            .last()
            .map(String::as_str),
        StorageIr::Root(RootPayload::Sum(sum)) => Some(match sum {
            SumStorage::Option { .. } => "Option",
            SumStorage::Nullable { .. } => "Nullable",
            SumStorage::Presence { .. } => "Presence",
            SumStorage::Result { .. } => "Result",
            SumStorage::Outcome { .. } => "Outcome",
        }),
        _ => None,
    }
}

pub(in crate::semantic::render::typescript) fn debug_grants<'a>(
    tokens: &mut Tokens<'a>,
    input: &FamilyInput<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    // Every nominal selection is issued by this module's real representation.
    // Private formatting is never granted by a TypeRef or spelling alone.
    for (index, candidate) in input.types.iter().enumerate() {
        owner.unit()?;
        let Some(name) = debug_name(candidate) else {
            continue;
        };
        tokens.syntax("const ", owner)?;
        temporary(tokens, index, owner)?;
        tokens.syntax("=binder.debugNominal(", owner)?;
        selected_representation(tokens, candidate, owner)?;
        tokens.syntax(",", owner)?;
        tokens.string(name, owner)?;
        tokens.syntax(");if(", owner)?;
        temporary(tokens, index, owner)?;
        tokens.syntax(".kind===\"err\")return ", owner)?;
        temporary(tokens, index, owner)?;
        tokens.syntax(";", owner)?;
    }
    Ok(())
}
pub(in crate::semantic::render::typescript) fn debug_list<'a>(
    tokens: &mut Tokens<'a>,
    input: &FamilyInput<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let mut first = true;
    for (index, candidate) in input.types.iter().enumerate() {
        owner.unit()?;
        if debug_name(candidate).is_none() {
            continue;
        }
        if !first {
            tokens.syntax(",", owner)?;
        }
        first = false;
        temporary(tokens, index, owner)?;
        tokens.syntax(".value", owner)?;
    }
    Ok(())
}
