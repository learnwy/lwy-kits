//! The ordinary six-case Outcome uses its original Store type, never a fabricated enum.
use crate::semantic::render::typescript::family_source::syntax::*;
use crate::semantic::render::typescript::{native_types::*, tokens::Tokens};
use crate::semantic::{
    graph::TypeId, render_control::SourceTypeRenderErrorV1, target_resource::SourceTargetWorkV1,
};

pub(in crate::semantic::render::typescript) fn select<'a>(
    tokens: &mut Tokens<'a>,
    ty: &NativeType<'a>,
    value: TypeId,
    error: TypeId,
    types: &'a [NativeType<'a>],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.syntax("binder.nominalSum<", owner)?;
    tokens.identifier(ty.name, owner)?;
    tokens.syntax(",readonly [readonly [", owner)?;
    child(tokens, value, types, owner)?;
    tokens.syntax("],readonly [", owner)?;
    child(tokens, error, types, owner)?;
    tokens.syntax(
        "],readonly [],readonly [],readonly [],readonly []]>({type:",
        owner,
    )?;
    source_type(tokens, ty, owner)?;
    tokens.syntax(",wrapper:", owner)?;
    tokens.identifier(ty.wrapper, owner)?;
    tokens.syntax(",cases:[", owner)?;
    for (index, (name, payload)) in [
        ("success", Some(value)),
        ("failure", Some(error)),
        ("denied", None),
        ("cancelled", None),
        ("deadline", None),
        ("unavailable", None),
    ]
    .into_iter()
    .enumerate()
    {
        owner.unit()?;
        if index != 0 {
            tokens.syntax(",", owner)?;
        }
        tokens.syntax("{name:", owner)?;
        tokens.string(name, owner)?;
        tokens.syntax(",fields:[", owner)?;
        if let Some(payload) = payload {
            representation(tokens, payload, types, owner)?;
        }
        tokens.syntax("]}", owner)?;
    }
    tokens.syntax("]})", owner)
}
