//! Canonical framed original requirements, independent of the emitted artifact.
use crate::semantic::codec_plan::CodecRequest;
use crate::semantic::target_binding_plan::TargetBindingReadErrorV1 as E;
use crate::semantic::target_binding_plan::generated_body::*;
use crate::semantic::target_resource::{TargetResourceReadErrorV1 as R, wire::closed_wire::*};
use crate::semantic::target_types::ValueOperationRoleV1 as Role;

pub(in crate::semantic::target_binding_plan) struct Frames {
    pub(in crate::semantic::target_binding_plan) parts: Vec<Vec<u8>>,
    pub(in crate::semantic::target_binding_plan) size: u64,
    pub(in crate::semantic::target_binding_plan) limit: u64,
}
pub(in crate::semantic::target_binding_plan) fn field<T: Wire>(
    parts: &mut Frames,
    value: &T,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let bytes = k.encoded_len(value)? as u64;
    let size = parts
        .size
        .checked_add(8)
        .and_then(|n| n.checked_add(bytes))
        .ok_or(R::Limit)?;
    if size > parts.limit {
        return Err(R::Limit.into());
    }
    k.admit_items(1)?;
    parts.parts.try_reserve(1).map_err(|_| R::Limit)?;
    let encoded = k.key(value)?;
    if encoded.len() as u64 != bytes {
        return Err(R::ProjectionMismatch.into());
    }
    parts.parts.push(encoded);
    parts.size = size;
    Ok(())
}

pub(in crate::semantic::target_binding_plan) fn signature(
    parts: &mut Frames,
    value: GeneratedBodySignatureV1<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    match value {
        GeneratedBodySignatureV1::Binding(v) => {
            field(parts, &0u64, k)?;
            field(parts, v, k)
        }
        GeneratedBodySignatureV1::TypeOperation(v) => {
            field(parts, &1u64, k)?;
            field(parts, v, k)
        }
    }
}

pub(in crate::semantic::target_binding_plan) fn representation(
    parts: &mut Frames,
    value: GeneratedBodyRepresentationInputV1<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    match value.value {
        GeneratedBodyValueV1::BindingParameter(v) => {
            field(parts, &0u64, k)?;
            field(parts, v, k)?;
        }
        GeneratedBodyValueV1::BindingReturn(v) => {
            field(parts, &1u64, k)?;
            field(parts, v, k)?;
        }
        GeneratedBodyValueV1::TypeParameter(v) => {
            field(parts, &2u64, k)?;
            field(parts, v, k)?;
        }
        GeneratedBodyValueV1::TypeReturn { r#type, ownership } => {
            field(parts, &3u64, k)?;
            field(parts, r#type, k)?;
            field(parts, &ownership, k)?;
        }
    }
    field(parts, value.revision, k)?;
    field(parts, value.binding, k)
}

pub(in crate::semantic::target_binding_plan) fn adapter(
    parts: &mut Frames,
    value: GeneratedBodyAdapterInputV1<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    field(parts, value.binding, k)?;
    signature(parts, value.signature, k)?;
    field(parts, &(value.representations.len() as u64), k)?;
    for item in value.representations {
        k.unit()?;
        representation(parts, *item, k)?;
    }
    Ok(())
}

pub(in crate::semantic::target_binding_plan) fn family_key(
    body: &GeneratedBodyPreInputsV1<'_>,
    binding: &crate::semantic::target_resource::TargetRequestBindingV1,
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
    field(&mut parts, &(body.representations.len() as u64), k)?;
    for item in body.representations {
        k.unit()?;
        representation(&mut parts, *item, k)?;
    }
    finish(parts, b"LWYCFM01", k)
}

pub(in crate::semantic::target_binding_plan) fn finish(
    parts: Frames,
    header: &[u8; 8],
    k: &mut Kernel<'_, '_>,
) -> Result<Vec<u8>, E> {
    let mut buffer = k.buffer(parts.size)?;
    k.append(&mut buffer, header)?;
    for part in parts.parts {
        k.unit()?;
        k.append(&mut buffer, &(part.len() as u64).to_be_bytes())?;
        k.append(&mut buffer, &part)?;
    }
    Ok(k.finish(buffer)?)
}

fn encode(
    body: &GeneratedBodyPreInputsV1<'_>,
    selected: &CodecRequest,
    index: u32,
    definition: &GeneratedBodyDefinitionV1<'_>,
    role: Role,
    limit: u64,
    k: &mut Kernel<'_, '_>,
) -> Result<Vec<u8>, E> {
    if definition.control.is_some() {
        return Err(R::ProjectionMismatch.into());
    }
    if limit < 8 {
        return Err(R::Limit.into());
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
    signature(&mut parts, definition.signature, k)?;
    field(&mut parts, definition.factory, k)?;
    field(&mut parts, definition.implementation, k)?;
    field(&mut parts, &definition.origin, k)?;
    field(&mut parts, &(definition.member_path.len() as u64), k)?;
    for value in definition.member_path {
        k.unit()?;
        field(&mut parts, value, k)?;
    }
    adapter(&mut parts, definition.wrapper, k)?;
    field(&mut parts, &(definition.helpers.len() as u64), k)?;
    for value in definition.helpers {
        k.unit()?;
        adapter(&mut parts, *value, k)?;
    }
    finish(parts, b"LWYCFK01", k)
}

pub(in crate::semantic::target_binding_plan) fn keys(
    body: &GeneratedBodyPreInputsV1<'_>,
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
