//! Admit the original pre-emission view before returning its checked owner.
use super::*;

pub(in crate::semantic::target_resource) fn prepare(
    request: &TypeEmissionRequest,
    options: &TargetTypeAssemblyOptionsV1<'_>,
    validation: &RenderValidationContext,
    identity: WorkIdentity,
    k: &mut Kernel<'_, '_>,
) -> Result<PreparedTargetTypeViewV1, (&'static str, E)> {
    let mut stage = "preparation.request";
    let result: Result<PreparedTargetTypeViewV1, E> = (|| {
        super::super::super::graph::provenance::provenance::range_request_bounds(request, k)?;
        super::super::super::graph::provenance::provenance::request(request, k)?;
        stage = "preparation.binding";
        if !k.equal(&request.graph.semantics, &validation.semantics)?
            || !k.equal(&options.binding.semantics, &request.graph.semantics)?
            || !k.equal(
                &options.binding.profile,
                &options.structural.package.profile.revision,
            )?
        {
            return Err(E::RequestMismatch);
        }
        stage = "preparation.internal-hasher";
        let admitted = super::super::super::kernel::internal_hasher::admit(
            request,
            &options.resource_inputs.declarations,
            options.binding,
            Some(&options.structural.package.profile),
            options.internal_hasher,
            Some(options.structural),
            k,
        )?;
        stage = "preparation.hasher-references";
        for body in &admitted.bodies {
            if let DefinitionBodyV1::InternalHasherBorrow {
                reference: TargetTypeRefV1::Library { declaration, .. },
                ..
            } = body
            {
                for support in &options.resource_inputs.support_types {
                    super::super::super::kernel::internal_hasher::reject_symbols(
                        support,
                        declaration,
                        k,
                    )?;
                }
            }
        }
        stage = "preparation.copy";
        let capacity = k
            .encoded_len(request)?
            .checked_add(k.encoded_len(options.resource_inputs)?)
            .and_then(|n| n.checked_mul(2))
            .ok_or(E::Limit)?;
        let capacity = capacity
            .checked_add(
                k.encoded_len(&options.structural.layouts)?
                    .checked_mul(2)
                    .ok_or(E::Limit)?,
            )
            .ok_or(E::Limit)?;
        let mut capacity = capacity;
        for body in &admitted.bodies {
            capacity = capacity
                .checked_add(k.encoded_len(body)?.checked_mul(2).ok_or(E::Limit)?)
                .ok_or(E::Limit)?;
        }
        #[cfg(test)]
        super::super::preparation_observer::attempting(k.work.performed(), capacity);
        k.work.admit_items(capacity as u64).map_err(|_| E::Limit)?;
        let mut result = PreparedTargetTypeViewV1 {
            request: None,
            closure: None,
            layouts: Vec::new(),
            references: super::super::super::model::key_index::KeyIndex::empty(),
            identity,
            cleanup: Cleanup::new(capacity)?,
        };
        #[cfg(test)]
        super::super::preparation_observer::reserved();
        result.request = Some(k.copy(request)?);
        #[cfg(test)]
        super::super::preparation_observer::adopted();
        let request = result.request.as_mut().ok_or(E::Encoding)?;
        // Definition IDs use numeric original-TypeId order, never decimal Wire-key order.
        // The borrowed request was already checked for duplicate IDs before copying.
        for index in 1..request.graph.nodes.len() {
            let mut at = index;
            while at > 0 {
                k.unit()?;
                if request.graph.nodes[at - 1].id < request.graph.nodes[at].id {
                    break;
                }
                request.graph.nodes.swap(at - 1, at);
                at -= 1;
            }
        }
        stage = "preparation.definition-closure";
        result.closure = Some(super::super::super::assembly::build::build_admitted(
            request,
            None,
            options.resource_inputs,
            &admitted.bodies,
            k,
        )?);
        #[cfg(test)]
        super::super::preparation_observer::adopted();
        let closure = result.closure.as_ref().ok_or(E::Encoding)?;
        stage = "preparation.definitions";
        super::super::super::graph::definitions::validate_core(
            &super::super::super::graph::definitions::DefinitionInputs {
                request,
                declarations: &closure.declarations,
                definitions: &closure.definitions,
                type_map: &closure.type_map,
            },
            &mut BTreeMap::new(),
            &mut result.references,
            k,
        )?;
        stage = "preparation.metadata";
        super::super::preparation_checks::validate(
            request,
            options,
            validation,
            closure,
            &result.references,
            k,
        )?;
        stage = "preparation.layouts";
        result.layouts = k.copy(&options.structural.layouts)?;
        Ok(result)
    })();
    result.map_err(|error| (stage, error))
}
