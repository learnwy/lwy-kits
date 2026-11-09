//! Actual function boundaries are measured by the same output sink as the artifact.
use super::*;
use crate::semantic::target_binding_plan::{
    CodecProgramFunctionRoleV1 as Role, CodecProgramFunctionSpanV1, GeneratedBodyEntryV1,
};
use crate::semantic::target_types::ValueOperationRoleV1 as Op;

pub(super) fn bytes<'a>(
    tokens: &mut Tokens<'a>,
    bytes: &[u8],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.syntax("new Uint8Array([", owner)?;
    for (index, byte) in bytes.iter().enumerate() {
        owner.unit()?;
        if index != 0 {
            tokens.syntax(",", owner)?;
        }
        tokens.push(TypeScriptTokenV1::Unsigned(u64::from(*byte)), owner)?;
    }
    tokens.syntax("])", owner)
}

/// Use each independently selected operation's real origin, never another selection's origin.
pub(super) fn origins(
    projection: &CodecProjectionV1,
    body: &GeneratedBodyPreInputsV1<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<[OriginId; 7], SourceTypeRenderErrorV1> {
    origins_from(
        projection,
        body.definitions
            .iter()
            .map(|definition| (definition.entry, definition.origin)),
        owner,
    )
}

pub(super) fn origins_v2(
    projection: &CodecProjectionV1,
    body: &GeneratedBodyPreInputsV2<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<[OriginId; 7], SourceTypeRenderErrorV1> {
    origins_from(
        projection,
        body.definitions
            .iter()
            .map(|definition| (definition.entry, definition.origin)),
        owner,
    )
}

fn origins_from<'a>(
    projection: &CodecProjectionV1,
    definitions: impl Iterator<Item = (GeneratedBodyEntryV1<'a>, OriginId)>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<[OriginId; 7], SourceTypeRenderErrorV1> {
    let request = owner.request();
    owner.with_wire(
        request,
        |k| {
            let mut found = [None; 7];
            for (entry, origin) in definitions {
                k.unit()?;
                let GeneratedBodyEntryV1::CodecOperation {
                    type_id,
                    role,
                    identity,
                } = entry
                else {
                    continue;
                };
                if type_id != projection.root || !k.equal(identity, &projection.identity)? {
                    continue;
                }
                let index = match role {
                    Op::CodecValue => 0,
                    Op::CodecEncode => 1,
                    Op::CodecDecode => 2,
                    Op::CodecToJson => 3,
                    Op::CodecFromJson => 4,
                    Op::CodecSchema => 5,
                    Op::CodecIdentity => 6,
                    _ => return Err(E::ProjectionMismatch),
                };
                if found[index].replace(origin).is_some() {
                    return Err(E::DuplicateKey);
                }
            }
            let [
                Some(a),
                Some(b),
                Some(c),
                Some(d),
                Some(e),
                Some(f),
                Some(g),
            ] = found
            else {
                return Err(E::MissingReference);
            };
            Ok([a, b, c, d, e, f, g])
        },
        rejected,
    )
}

pub(super) fn marker<'a>(
    tokens: &mut Tokens<'a>,
    label: u32,
    origin: OriginId,
    start: bool,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.push(
        if start {
            TypeScriptTokenV1::SpanStart { label, origin }
        } else {
            TypeScriptTokenV1::SpanEnd(label)
        },
        owner,
    )
}

pub(super) fn collect(
    all: Vec<Names>,
    measured: &[TypeScriptMarkedSpanV1],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<CodecProgramFunctionSpanV1>, SourceTypeRenderErrorV1> {
    let count = all
        .len()
        .checked_mul(8)
        .ok_or_else(|| SourceTypeRenderErrorV1::Rejected(rejected(E::Limit)))?;
    if measured.len() != count {
        return owner.reject(rejected(E::ProjectionMismatch));
    }
    let mut functions = reserve(count, owner)?;
    for (ordinal, names) in all.into_iter().enumerate() {
        for (offset, (role, export)) in [
            (Role::Run, names.run),
            (Role::Value, names.value),
            (Role::Encode, names.encode),
            (Role::Decode, names.decode),
            (Role::ToJson, names.to_json),
            (Role::FromJson, names.from_json),
            (Role::Schema, names.schema),
            (Role::Identity, names.version),
        ]
        .into_iter()
        .enumerate()
        {
            owner.unit()?;
            let label = ordinal * 8 + offset;
            let span = &measured[label];
            if span.label as usize != label || span.span.start >= span.span.end {
                return owner.reject(rejected(E::ProjectionMismatch));
            }
            functions.push(CodecProgramFunctionSpanV1 {
                request_index: names.request_index,
                role,
                export,
                start: span.span.start,
                end: span.span.end,
                origin: span.span.origin,
            });
        }
    }
    Ok(functions)
}
