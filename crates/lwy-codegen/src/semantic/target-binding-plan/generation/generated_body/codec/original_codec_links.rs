//! Rejoin finally admitted actual Codec links to the caller's independent requirements.
use crate::semantic::codec_plan::CodecRequest;
use crate::semantic::target_binding_plan::TargetBindingReadErrorV1 as E;
use crate::semantic::target_binding_plan::generated_body::*;
use crate::semantic::target_binding_plan::generated_body::checks::compare;
use crate::semantic::target_resource::{TargetResourceReadErrorV1 as R, wire::closed_wire::*};
use crate::semantic::target_types::ValueOperationRoleV1;

fn adapter(
    expected: GeneratedBodyAdapterInputV1<'_>,
    actual: &GeneratedBodyAdapterV1,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    if !k.equal(expected.binding, actual.binding())?
        || !compare::signature(expected.signature, actual.signature(), k)?
        || expected.representations.len() != actual.representations().len()
    {
        return Ok(false);
    }
    for (wanted, got) in expected
        .representations
        .iter()
        .zip(actual.representations())
    {
        k.unit()?;
        if !compare::value(wanted.value, got.value(), k)?
            || !k.equal(wanted.revision, got.revision())?
            || !k.equal(wanted.binding, got.binding())?
        {
            return Ok(false);
        }
    }
    Ok(true)
}

pub(in crate::semantic::target_binding_plan) fn verify(
    expected: &GeneratedBodyPreInputsV1<'_>,
    actual: &[GeneratedBodyLinkV1],
    selected: &CodecRequest,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let mut expected_count = 0usize;
    let mut selected_roles = 0u8;
    for definition in expected.definitions {
        k.unit()?;
        if !matches!(
            definition.entry,
            GeneratedBodyEntryV1::CodecOperation { .. }
        ) {
            continue;
        }
        if let GeneratedBodyEntryV1::CodecOperation {
            type_id,
            role,
            identity,
        } = definition.entry
        {
            if type_id == selected.root && k.equal(identity, &selected.identity)? {
                let bit = match role {
                    ValueOperationRoleV1::CodecValue => 1,
                    ValueOperationRoleV1::CodecEncode => 2,
                    ValueOperationRoleV1::CodecDecode => 4,
                    ValueOperationRoleV1::CodecToJson => 8,
                    ValueOperationRoleV1::CodecFromJson => 16,
                    ValueOperationRoleV1::CodecSchema => 32,
                    ValueOperationRoleV1::CodecIdentity => 64,
                    _ => return Err(R::ProjectionMismatch.into()),
                };
                if selected_roles & bit != 0 {
                    return Err(R::DuplicateKey.into());
                }
                selected_roles |= bit;
            }
        }
        expected_count = expected_count.checked_add(1).ok_or(R::Limit)?;
        let mut found = None;
        for group in actual {
            for entry in group.entries() {
                k.unit()?;
                if compare::entry(definition.entry, entry.entry(), k)?
                    && found.replace((group, entry)).is_some()
                {
                    return Err(R::DuplicateKey.into());
                }
            }
        }
        let (group, entry) = found.ok_or(R::MissingReference)?;
        if !k.equal(group.profile(), expected.profile.profile)?
            || !k.equal(group.contract(), expected.profile.contract)?
            || !k.equal(&group.capability().contract, expected.profile.contract)?
            || !k.equal(&group.factory().target, definition.factory)?
            || !k.equal(&entry.implementation().target, definition.implementation)?
            || entry.implementation().origin != definition.origin
            || !compare::signature(definition.signature, entry.signature(), k)?
            || !compare::path(definition.member_path, entry.member_path(), k)?
            || !compare::control(definition.control, entry.control(), k)?
            || !adapter(definition.wrapper, entry.wrapper(), k)?
            || definition.helpers.len() != entry.helpers().len()
            || entry.private_hash().is_some()
        {
            return Err(R::ProjectionMismatch.into());
        }
        for (wanted, got) in definition.helpers.iter().zip(entry.helpers()) {
            k.unit()?;
            if !adapter(*wanted, got, k)? {
                return Err(R::HelperMismatch.into());
            }
        }
    }
    let mut actual_count = 0usize;
    for group in actual {
        for entry in group.entries() {
            k.unit()?;
            if matches!(entry.entry(), GeneratedBodyEntryV1::CodecOperation { .. }) {
                actual_count = actual_count.checked_add(1).ok_or(R::Limit)?;
            }
        }
    }
    if actual_count != expected_count || selected_roles != 127 {
        return Err(R::ProjectionMismatch.into());
    }
    Ok(())
}
