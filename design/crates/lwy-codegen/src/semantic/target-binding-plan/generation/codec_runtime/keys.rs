//! Exact original V2 facts, framed independently of candidate artifacts.
use super::*;
use crate::semantic::{
    codec_plan::CodecRequest,
    target_binding_plan::{
        GeneratedBodyEntryV1, TargetBindingReadErrorV1 as E,
        generated_body::codec::original_codec_keys::{
            Frames, adapter, field, finish, representation, signature,
        },
    },
    target_resource::{
        TargetRequestBindingV1, TargetResourceReadErrorV1 as R, wire::closed_wire::*,
    },
    target_types::ValueOperationRoleV1 as Role,
};
mod definitions;
mod dynamic;
mod source_native;
pub(in crate::semantic::target_binding_plan) mod complete;
pub(in crate::semantic::target_binding_plan) use definitions::codec_definitions;
pub(in crate::semantic::target_binding_plan) use source_native::check as source_native_pair;

fn adapter_v2(
    parts: &mut Frames,
    value: GeneratedBodyAdapterInputV2<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    match value {
        GeneratedBodyAdapterInputV2::DirectV1(value) => {
            field(parts, &0u64, k)?;
            adapter(parts, value, k)
        }
        GeneratedBodyAdapterInputV2::CodecV1(value) => {
            field(parts, &1u64, k)?;
            field(parts, value, k)
        }
    }
}
fn representation_v2(
    parts: &mut Frames,
    value: GeneratedBodyRepresentationInputV2<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    match value {
        GeneratedBodyRepresentationInputV2::DirectV1(value) => {
            field(parts, &0u64, k)?;
            representation(parts, value, k)
        }
        GeneratedBodyRepresentationInputV2::CodecV1(value) => {
            field(parts, &1u64, k)?;
            field(parts, value, k)
        }
    }
}

/// Complete original family data includes the full independently selected ABI.
pub(in crate::semantic::target_binding_plan) fn family_key(
    body: &GeneratedBodyPreInputsV2<'_>,
    binding: &TargetRequestBindingV1,
    k: &mut Kernel<'_, '_>,
) -> Result<Vec<u8>, E> {
    let mut parts = Frames {
        parts: Vec::new(),
        size: 8,
        limit: k.byte_limit(),
    };
    field(&mut parts, binding, k)?;
    field(&mut parts, body.profile.profile, k)?;
    field(&mut parts, body.profile.contract, k)?;
    field(&mut parts, body.codec_runtime, k)?;
    field(&mut parts, &(body.representations.len() as u64), k)?;
    for item in body.representations {
        k.unit()?;
        representation_v2(&mut parts, *item, k)?;
    }
    finish(parts, b"LWYCFM02", k)
}

fn encode(
    body: &GeneratedBodyPreInputsV2<'_>,
    selected: &CodecRequest,
    index: u32,
    definition: &GeneratedBodyDefinitionV2<'_>,
    role: Role,
    limit: u64,
    k: &mut Kernel<'_, '_>,
) -> Result<Vec<u8>, E> {
    if definition.control.is_some() || limit < 8 {
        return Err(R::ProjectionMismatch.into());
    }
    let mut parts = Frames {
        parts: Vec::new(),
        size: 8,
        limit,
    };
    field(&mut parts, &index, k)?;
    field(&mut parts, selected, k)?;
    field(&mut parts, &role, k)?;
    field(&mut parts, body.profile.profile, k)?;
    field(&mut parts, body.profile.contract, k)?;
    field(&mut parts, &body.codec_runtime.revision, k)?;
    signature(&mut parts, definition.signature, k)?;
    field(&mut parts, definition.factory, k)?;
    field(&mut parts, definition.implementation, k)?;
    field(&mut parts, &definition.origin, k)?;
    field(&mut parts, &(definition.member_path.len() as u64), k)?;
    for value in definition.member_path {
        k.unit()?;
        field(&mut parts, value, k)?;
    }
    adapter_v2(&mut parts, definition.wrapper, k)?;
    field(&mut parts, &(definition.helpers.len() as u64), k)?;
    for value in definition.helpers {
        k.unit()?;
        adapter_v2(&mut parts, *value, k)?;
    }
    finish(parts, b"LWYCFK02", k)
}

/// Seven role identities retain exact operation, selected adapters and output symbols.
pub(in crate::semantic::target_binding_plan) fn keys(
    body: &GeneratedBodyPreInputsV2<'_>,
    selected: &CodecRequest,
    index: u32,
    k: &mut Kernel<'_, '_>,
) -> Result<[Vec<u8>; 7], E> {
    let mut output: [Option<Vec<u8>>; 7] = [None, None, None, None, None, None, None];
    let mut used = 0u64;
    for definition in body.definitions {
        k.unit()?;
        let GeneratedBodyEntryV1::CodecOperation {
            type_id,
            role,
            identity,
        } = definition.entry
        else {
            continue;
        };
        if type_id != selected.root || !k.equal(identity, &selected.identity)? {
            continue;
        }
        let slot = match role {
            Role::CodecValue => 0,
            Role::CodecEncode => 1,
            Role::CodecDecode => 2,
            Role::CodecToJson => 3,
            Role::CodecFromJson => 4,
            Role::CodecSchema => 5,
            Role::CodecIdentity => 6,
            _ => return Err(R::ProjectionMismatch.into()),
        };
        if output[slot].is_some() {
            return Err(R::DuplicateKey.into());
        }
        let remaining = k.byte_limit().checked_sub(used).ok_or(R::Limit)?;
        let encoded = encode(body, selected, index, definition, role, remaining, k)?;
        used = used.checked_add(encoded.len() as u64).ok_or(R::Limit)?;
        output[slot] = Some(encoded);
    }
    let [
        Some(a),
        Some(b),
        Some(c),
        Some(d),
        Some(e),
        Some(f),
        Some(g),
    ] = output
    else {
        return Err(R::MissingReference.into());
    };
    Ok([a, b, c, d, e, f, g])
}
