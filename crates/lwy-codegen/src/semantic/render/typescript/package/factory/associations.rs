//! Project the actual factory spans into operation indexes before common admission.
use super::super::super::{
    factory_source::ActualFactorySignature, generated_completion::FactoryEmission,
};
use crate::semantic::render::typescript::package::assembly::collect;
use crate::semantic::render::typescript::package::core::model::*;
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1, target_binding_plan::GeneratedBodyEntryV1,
    target_resource::*,
};

pub(in crate::semantic::render::typescript::package) fn generated(
    factories: &[FactoryEmission<'_>],
    draft: &mut Draft,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let request = owner.request();
    for factory in factories {
        for entry in &factory.actual.entries {
            owner.unit()?;
            let ActualFactorySignature::TypeOperation(actual) = factory.actual.signature(entry)
            else {
                continue;
            };
            let (type_id, role, member, identity) = match entry.identity.read() {
                GeneratedBodyEntryV1::TypeOperation {
                    type_id,
                    role,
                    member,
                } => (type_id, role, member, None),
                GeneratedBodyEntryV1::CodecOperation {
                    type_id,
                    role,
                    identity,
                } if role.is_codec() => (type_id, role, None, Some(identity)),
                _ => return owner.reject(rejected(TargetResourceReadErrorV1::ProjectionMismatch)),
            };
            let binding = owner.with_wire(
                request,
                |k| {
                    let mut operation = None;
                    for (index, candidate) in draft.types().api.operations.iter().enumerate() {
                        k.unit()?;
                        if candidate.type_id != type_id || candidate.role != role {
                            continue;
                        }
                        let same = match (member, candidate.member.as_deref()) {
                            (Some(a), Some(b)) => k
                                .compare_bytes(a.as_bytes(), b.as_bytes())
                                .map_err(|_| TargetResourceReadErrorV1::Limit)?
                                .is_eq(),
                            (None, None) => true,
                            _ => false,
                        };
                        let identity_matches = match identity {
                            Some(identity) => {
                                let selection = draft
                                    .codec_requests
                                    .get(index)
                                    .copied()
                                    .flatten()
                                    .ok_or(TargetResourceReadErrorV1::MissingReference)?;
                                let codec = request
                                    .codecs
                                    .get(selection)
                                    .ok_or(TargetResourceReadErrorV1::MissingReference)?;
                                codec.root == type_id && k.equal(&codec.identity, identity)?
                            }
                            None => same,
                        };
                        if identity_matches {
                            if operation.is_some() {
                                return Err(TargetResourceReadErrorV1::DuplicateKey);
                            }
                            if !k.equal(&candidate.signature, actual.read())? {
                                return Err(TargetResourceReadErrorV1::ProjectionMismatch);
                            }
                            operation = Some(index);
                        }
                    }
                    let index = operation.ok_or(TargetResourceReadErrorV1::MissingReference)?;
                    let target = &draft.types().api.operations[index].target;
                    if !k.equal(target, &entry.compiler_symbol)? {
                        return Err(TargetResourceReadErrorV1::SymbolMismatch);
                    }
                    let mut helpers = Vec::new();
                    if let Some(hash) = &entry.private_hash {
                        let capacity = 5usize
                            .checked_add(hash.consumers.len())
                            .ok_or(TargetResourceReadErrorV1::Limit)?;
                        k.admit_items(capacity as u64)
                            .map_err(|_| TargetResourceReadErrorV1::Limit)?;
                        helpers
                            .try_reserve_exact(capacity)
                            .map_err(|_| TargetResourceReadErrorV1::Limit)?;
                        let ports = entry
                            .adapters
                            .direct_wrapper()
                            .map_err(|_| TargetResourceReadErrorV1::HelperMismatch)?;
                        let result = ports
                            .representations
                            .last()
                            .ok_or(TargetResourceReadErrorV1::MissingReference)?;
                        for selected in [
                            hash.registration.binding,
                            hash.receiver.binding,
                            hash.issuer.binding,
                            hash.contribution.binding,
                            result.binding,
                        ]
                        .into_iter()
                        .chain(hash.consumers.iter().map(|consumer| consumer.attachment))
                        {
                            let key = HelperKeyV1 {
                                contract_id: k.copy(&selected.requirement.contract_id)?,
                                revision: k.copy(&selected.requirement.revision)?,
                                symbol: k.copy(&selected.symbol_id)?,
                            };
                            if !k.contains(&helpers, &key)? {
                                helpers.push(key);
                            }
                        }
                        let order = k.order(&helpers, |key| key)?;
                        let mut sorted = Vec::new();
                        k.admit_items(helpers.len() as u64)
                            .map_err(|_| TargetResourceReadErrorV1::Limit)?;
                        sorted
                            .try_reserve_exact(helpers.len())
                            .map_err(|_| TargetResourceReadErrorV1::Limit)?;
                        for index in order {
                            sorted.push(k.copy(&helpers[index])?);
                        }
                        helpers = sorted;
                    }
                    Ok(SymbolBindingV1 {
                        target: k.copy(target)?,
                        declaration_start: entry.compiler_span.start,
                        declaration_end: entry.compiler_span.end,
                        origin: entry.implementation.origin,
                        helpers,
                    })
                },
                rejected,
            )?;
            collect::append(&mut draft.parts().1.symbol_bindings, [binding], 1, owner)?;
        }
    }
    Ok(())
}

pub(in crate::semantic::render::typescript::package) fn operation_links(
    draft: &mut Draft,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let request = owner.request();
    // The resource's positional symbol indexes refer to artifact/module/name
    // order. Canonical admission deliberately does not repair this target-owned
    // table. Sort before assigning links, using the existing bounded Wire keys.
    owner.with_wire(
        request,
        |k| {
            let projection = draft.projection.as_mut().expect("live projection");
            let mut keys = Vec::new();
            let mut sorted = Vec::new();
            k.admit_items(projection.symbol_bindings.len() as u64)
                .map_err(|_| TargetResourceReadErrorV1::Limit)?;
            keys.try_reserve_exact(projection.symbol_bindings.len())
                .map_err(|_| TargetResourceReadErrorV1::Limit)?;
            sorted
                .try_reserve_exact(projection.symbol_bindings.len())
                .map_err(|_| TargetResourceReadErrorV1::Limit)?;
            for binding in &projection.symbol_bindings {
                k.unit()?;
                // Three nested, finite sequences preserve the same lexicographic
                // value boundaries as the shared record key, including module prefixes.
                keys.push(vec![
                    vec![k.copy(&binding.target.artifact)?],
                    k.copy(&binding.target.module)?,
                    vec![k.copy(&binding.target.name)?],
                ]);
            }
            for position in k.order(&keys, |key| key)? {
                k.unit()?;
                sorted.push(k.copy(&projection.symbol_bindings[position])?);
            }
            projection.symbol_bindings = sorted;
            Ok::<_, TargetResourceReadErrorV1>(())
        },
        rejected,
    )?;
    let links = owner.with_wire(
        request,
        |k| {
            let (types, projection) = (
                draft.output.read(),
                draft.projection.as_ref().expect("live projection"),
            );
            k.admit_items(types.api.operations.len() as u64)
                .map_err(|_| TargetResourceReadErrorV1::Limit)?;
            let mut links = Vec::new();
            links
                .try_reserve_exact(types.api.operations.len())
                .map_err(|_| TargetResourceReadErrorV1::Limit)?;
            for (index, operation) in types.api.operations.iter().enumerate() {
                k.unit()?;
                let mapped = k
                    .find(&projection.type_map, &operation.type_id, |entry| {
                        &entry.type_id
                    })?
                    .ok_or(TargetResourceReadErrorV1::MissingReference)?;
                let mut symbol = None;
                for (position, binding) in projection.symbol_bindings.iter().enumerate() {
                    k.unit()?;
                    if k.equal(&binding.target, &operation.target)? {
                        symbol = Some(
                            u32::try_from(position)
                                .map_err(|_| TargetResourceReadErrorV1::Limit)?,
                        );
                    }
                }
                let codec_identity = if operation.role.is_codec() {
                    if let Some(selection) = draft.codec_requests.get(index).copied().flatten() {
                        let selected = request
                            .codecs
                            .get(selection)
                            .ok_or(TargetResourceReadErrorV1::MissingReference)?;
                        let selection = u32::try_from(selection)
                            .map_err(|_| TargetResourceReadErrorV1::Limit)?;
                        let projection = k
                            .find(&projection.codec_projections, &selection, |codec| {
                                &codec.request_index
                            })?
                            .ok_or(TargetResourceReadErrorV1::MissingReference)?;
                        if projection.root != operation.type_id
                            || selected.root != operation.type_id
                            || !k.equal(&projection.identity, &selected.identity)?
                        {
                            return Err(TargetResourceReadErrorV1::ProjectionMismatch);
                        }
                        Some(k.copy(&selected.identity)?)
                    } else {
                        // Member identity is checked against one exact named request.
                        // A role alone cannot choose among multiple codecs of one root.
                        let mut selected = None;
                        for projection in &projection.codec_projections {
                            k.unit()?;
                            let slot = super::super::super::names::indexed(
                                "codec_",
                                projection.request_index as usize,
                                k,
                            )?;
                            if projection.root == operation.type_id
                                && k.equal(&operation.member, &Some(slot))?
                            {
                                if selected.is_some() {
                                    return Err(TargetResourceReadErrorV1::DuplicateKey);
                                }
                                selected = Some(k.copy(&projection.identity)?);
                            }
                        }
                        Some(selected.ok_or(TargetResourceReadErrorV1::MissingReference)?)
                    }
                } else {
                    if !draft.codec_requests.is_empty()
                        && draft.codec_requests.get(index).copied().flatten().is_some()
                    {
                        return Err(TargetResourceReadErrorV1::ProjectionMismatch);
                    }
                    None
                };
                links.push(OperationLinkV1 {
                    operation: u32::try_from(index)
                        .map_err(|_| TargetResourceReadErrorV1::Limit)?,
                    definition: mapped.definition,
                    codec_identity,
                    symbol: symbol.ok_or(TargetResourceReadErrorV1::MissingReference)?,
                });
            }
            Ok(links)
        },
        rejected,
    )?;
    draft.parts().1.operation_links = links;
    Ok(())
}
