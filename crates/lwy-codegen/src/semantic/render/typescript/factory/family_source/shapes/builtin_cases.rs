//! Builtin sum cases retain their source names and genuine ordinary family ports.
use crate::semantic::render::typescript::builtin_sums::BuiltinSum;
use crate::semantic::render::typescript::family_source::model::FamilyMember as M;
use crate::semantic::render::typescript::native_types::mismatch;
use crate::semantic::render::typescript::representation::{RootPayload, StorageIr, SumStorage};
use crate::semantic::{
    graph::TypeId, render_control::SourceTypeRenderErrorV1, target_resource::SourceTargetWorkV1,
};

fn names(sum: &SumStorage) -> &'static [&'static str] {
    match sum {
        SumStorage::Option { .. } => BuiltinSum::Option.cases(),
        SumStorage::Nullable { .. } => BuiltinSum::Nullable.cases(),
        SumStorage::Presence { .. } => BuiltinSum::Presence.cases(),
        SumStorage::Result { .. } => BuiltinSum::Result.cases(),
        SumStorage::Outcome { .. } => BuiltinSum::Outcome.cases(),
    }
}

pub(in crate::semantic::render::typescript) fn case(
    storage: &StorageIr<'_>,
    index: u32,
) -> Option<(&'static str, Option<TypeId>)> {
    let StorageIr::Root(RootPayload::Sum(sum)) = storage else {
        return None;
    };
    let name = *names(sum).get(index as usize)?;
    let payload = match (sum, index) {
        (
            SumStorage::Option { value }
            | SumStorage::Nullable { value }
            | SumStorage::Presence { value },
            1,
        )
        | (SumStorage::Result { value, .. } | SumStorage::Outcome { value, .. }, 0) => Some(*value),
        (SumStorage::Result { error, .. } | SumStorage::Outcome { error, .. }, 1) => Some(*error),
        _ => None,
    };
    Some((name, payload))
}

pub(in crate::semantic::render::typescript) fn member(
    storage: &StorageIr<'_>,
    name: Option<&str>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Option<M>, SourceTypeRenderErrorV1> {
    let StorageIr::Root(RootPayload::Sum(sum)) = storage else {
        return Ok(None);
    };
    let Some(name) = name else {
        return owner.reject(mismatch());
    };
    for (index, expected) in names(sum).iter().enumerate() {
        owner.unit()?;
        if !owner
            .compare_bytes(name.as_bytes(), expected.as_bytes())?
            .is_eq()
        {
            continue;
        }
        return Ok(Some(match sum {
            SumStorage::Option { .. }
            | SumStorage::Nullable { .. }
            | SumStorage::Presence { .. } => {
                if index == 0 {
                    M::Empty
                } else {
                    M::Present
                }
            }
            SumStorage::Result { .. } => {
                if index == 0 {
                    M::Ok
                } else {
                    M::Err
                }
            }
            SumStorage::Outcome { .. } => M::Case(index as u32),
        }));
    }
    owner.reject(mismatch())
}

pub(in crate::semantic::render::typescript) fn check(
    storage: &StorageIr<'_>,
    selected: M,
    name: Option<&str>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    if !matches!(storage, StorageIr::Root(RootPayload::Sum(_))) {
        return Ok(());
    }
    let index = match selected {
        M::Empty | M::Ok => 0,
        M::Present | M::Err => 1,
        M::Case(index) => index,
        _ => return Ok(()),
    };
    let Some((expected, _)) = case(storage, index) else {
        return owner.reject(mismatch());
    };
    let Some(actual) = name else {
        return owner.reject(mismatch());
    };
    if !owner
        .compare_bytes(expected.as_bytes(), actual.as_bytes())?
        .is_eq()
    {
        return owner.reject(mismatch());
    }
    Ok(())
}
