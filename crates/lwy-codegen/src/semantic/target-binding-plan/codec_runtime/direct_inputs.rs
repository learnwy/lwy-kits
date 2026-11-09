//! Lend genuine direct selections to the unchanged direct validator.
use super::*;
use crate::semantic::{
    target_binding_plan::*,
    target_resource::{TargetResourceReadErrorV1 as R, closed_wire::*},
};

pub(in crate::semantic::target_binding_plan) fn with_direct<Rs>(
    body: &GeneratedBodyPreInputsV2<'_>,
    k: &mut Kernel<'_, '_>,
    read: impl FnOnce(
        &GeneratedBodyPreInputsV1<'_>,
        &mut Kernel<'_, '_>,
    ) -> Result<Rs, TargetBindingReadErrorV1>,
) -> Result<Rs, TargetBindingReadErrorV1> {
    let capacity = body
        .definitions
        .len()
        .checked_add(body.wrappers.len())
        .and_then(|n| n.checked_add(body.helpers.len()))
        .and_then(|n| n.checked_add(body.representations.len()))
        .ok_or(R::Limit)?;
    k.admit_items(capacity as u64)?;
    let mut wrappers = Vec::new();
    let mut helpers = Vec::new();
    let mut representations = Vec::new();
    let mut helper_sets = Vec::new();
    wrappers
        .try_reserve_exact(body.wrappers.len())
        .map_err(|_| R::Limit)?;
    helpers
        .try_reserve_exact(body.helpers.len())
        .map_err(|_| R::Limit)?;
    representations
        .try_reserve_exact(body.representations.len())
        .map_err(|_| R::Limit)?;
    helper_sets
        .try_reserve_exact(body.definitions.len())
        .map_err(|_| R::Limit)?;
    for item in body.wrappers {
        k.unit()?;
        if let GeneratedBodyAdapterInputV2::DirectV1(value) = item {
            wrappers.push(*value);
        }
    }
    for item in body.helpers {
        k.unit()?;
        if let GeneratedBodyAdapterInputV2::DirectV1(value) = item {
            helpers.push(*value);
        }
    }
    for item in body.representations {
        k.unit()?;
        if let GeneratedBodyRepresentationInputV2::DirectV1(value) = item {
            representations.push(*value);
        }
    }
    for definition in body.definitions {
        k.unit()?;
        if matches!(definition.wrapper, GeneratedBodyAdapterInputV2::CodecV1(_)) {
            continue;
        }
        let GeneratedBodyAdapterInputV2::DirectV1(_) = definition.wrapper else {
            return Err(R::HelperMismatch.into());
        };
        k.admit_items(definition.helpers.len() as u64)?;
        let mut selected = Vec::new();
        selected
            .try_reserve_exact(definition.helpers.len())
            .map_err(|_| R::Limit)?;
        for helper in definition.helpers {
            k.unit()?;
            let GeneratedBodyAdapterInputV2::DirectV1(helper) = helper else {
                return Err(R::HelperMismatch.into());
            };
            selected.push(*helper);
        }
        helper_sets.push((definition, selected));
    }
    k.admit_items(helper_sets.len() as u64)?;
    let mut definitions = Vec::new();
    definitions
        .try_reserve_exact(helper_sets.len())
        .map_err(|_| R::Limit)?;
    for (definition, selected) in &helper_sets {
        let GeneratedBodyAdapterInputV2::DirectV1(wrapper) = definition.wrapper else {
            return Err(R::HelperMismatch.into());
        };
        definitions.push(GeneratedBodyDefinitionV1 {
            entry: definition.entry,
            signature: definition.signature,
            factory: definition.factory,
            implementation: definition.implementation,
            member_path: definition.member_path,
            wrapper,
            helpers: selected,
            control: definition.control,
            origin: definition.origin,
        });
    }
    read(
        &GeneratedBodyPreInputsV1 {
            profile: body.profile,
            factories: body.factories,
            definitions: &definitions,
            wrappers: &wrappers,
            helpers: &helpers,
            representations: &representations,
            contracts: body.contracts,
        },
        k,
    )
}
