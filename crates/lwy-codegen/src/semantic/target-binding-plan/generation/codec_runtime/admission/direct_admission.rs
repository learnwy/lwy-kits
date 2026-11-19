//! The existing strict direct admission receives only real direct port records.
use super::*;
use crate::semantic::target_binding_plan::{
    GeneratedBodyAdapterInputV1, GeneratedBodyAdmissionV1, GeneratedBodyEmissionV1,
    GeneratedBodyEntryLinkInputV1, GeneratedBodyLinkInputV1, GeneratedBodyLinkV1,
    TargetBindingInputsV1, TargetBindingPlanV1, TargetBindingReadErrorV1 as E, generated_body,
};
use crate::semantic::target_resource::TargetResourceReadErrorV1 as R;
fn direct(value: GeneratedBodyAdapterInputV2<'_>) -> Result<GeneratedBodyAdapterInputV1<'_>, E> {
    match value {
        GeneratedBodyAdapterInputV2::DirectV1(value) => Ok(value),
        _ => Err(R::HelperMismatch.into()),
    }
}
fn helpers<'a>(
    values: &[GeneratedBodyAdapterInputV2<'a>],
    k: &mut Kernel<'_, '_>,
) -> Result<Vec<GeneratedBodyAdapterInputV1<'a>>, E> {
    k.admit_items(values.len() as u64)?;
    let mut output = Vec::new();
    output
        .try_reserve_exact(values.len())
        .map_err(|_| R::Limit)?;
    for value in values {
        k.unit()?;
        output.push(direct(*value)?);
    }
    Ok(output)
}
pub(in crate::semantic::target_binding_plan) fn admit(
    plan: &TargetBindingPlanV1,
    inputs: &TargetBindingInputsV1<'_>,
    admission: &GeneratedBodyAdmissionV2<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<Vec<GeneratedBodyLinkV1>, E> {
    super::with_direct(admission.original, k, |original, k| {
        k.admit_items(admission.emissions.len() as u64)?;
        let mut emitted_helpers = Vec::new();
        emitted_helpers
            .try_reserve_exact(admission.emissions.len())
            .map_err(|_| R::Limit)?;
        for actual in admission.emissions {
            k.unit()?;
            if matches!(actual.wrapper, GeneratedBodyAdapterInputV2::CodecV1(_)) {
                continue;
            }
            emitted_helpers.push((actual, helpers(actual.helpers, k)?));
        }
        k.admit_items(emitted_helpers.len() as u64)?;
        let mut emissions = Vec::new();
        emissions
            .try_reserve_exact(emitted_helpers.len())
            .map_err(|_| R::Limit)?;
        for (actual, helpers) in &emitted_helpers {
            emissions.push(GeneratedBodyEmissionV1 {
                entry: actual.entry,
                signature: actual.signature,
                factory: actual.factory,
                implementation: actual.implementation,
                member_path: actual.member_path,
                wrapper: direct(actual.wrapper)?,
                helpers,
                control: actual.control,
                private_hash: actual.private_hash,
            });
        }
        k.admit_items(admission.links.len() as u64)?;
        let mut candidate_helpers = Vec::new();
        candidate_helpers
            .try_reserve_exact(admission.links.len())
            .map_err(|_| R::Limit)?;
        for group in admission.links {
            k.admit_items(group.entries.len() as u64)?;
            let mut entries = Vec::new();
            entries
                .try_reserve_exact(group.entries.len())
                .map_err(|_| R::Limit)?;
            for entry in group.entries {
                k.unit()?;
                if matches!(entry.wrapper, GeneratedBodyAdapterInputV2::CodecV1(_)) {
                    continue;
                }
                entries.push((entry, helpers(entry.helpers, k)?));
            }
            candidate_helpers.push((group, entries));
        }
        k.admit_items(candidate_helpers.len() as u64)?;
        let mut entry_groups = Vec::new();
        entry_groups
            .try_reserve_exact(candidate_helpers.len())
            .map_err(|_| R::Limit)?;
        for (_, group) in &candidate_helpers {
            k.admit_items(group.len() as u64)?;
            let mut entries = Vec::new();
            entries
                .try_reserve_exact(group.len())
                .map_err(|_| R::Limit)?;
            for (entry, helpers) in group {
                entries.push(GeneratedBodyEntryLinkInputV1 {
                    entry: entry.entry,
                    signature: entry.signature,
                    implementation: entry.implementation,
                    member_path: entry.member_path,
                    wrapper: direct(entry.wrapper)?,
                    helpers,
                    control: entry.control,
                    private_hash: entry.private_hash,
                });
            }
            entry_groups.push(entries);
        }
        k.admit_items(admission.links.len() as u64)?;
        let mut links = Vec::new();
        links
            .try_reserve_exact(admission.links.len())
            .map_err(|_| R::Limit)?;
        for (group, entries) in admission.links.iter().zip(&entry_groups) {
            links.push(GeneratedBodyLinkInputV1 {
                binding: group.binding,
                profile: group.profile,
                contract: group.contract,
                capability: group.capability,
                factory: group.factory,
                entries,
            });
        }
        generated_body::admit_direct_subset(
            plan,
            inputs,
            &GeneratedBodyAdmissionV1 {
                profile: original.profile,
                factories: admission.factories,
                definitions: original.definitions,
                emissions: &emissions,
                links: &links,
                wrappers: original.wrappers,
                helpers: original.helpers,
                representations: original.representations,
                contracts: original.contracts,
            },
            k,
        )
    })
}
