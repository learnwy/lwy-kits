//! Exact accepted Range binding, private wire support and companion associations.
use super::super::{kernel::Kernel, *};
use crate::semantic::{graph::*, range_protocol::*, request::*};
use TargetResourceReadErrorV1 as E;
pub(in crate::semantic::target_resource) fn bindings(
    request: &TypeEmissionRequest,
    bindings: &[RangeProtocolBindingV1],
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let mut previous = None;
    for binding in bindings {
        k.unit()?;
        if previous.is_some_and(|old| old >= binding.range) {
            return Err(E::RangeMismatch);
        }
        previous = Some(binding.range);
        let node = k
            .find(&request.graph.nodes, &binding.range, |node| &node.id)?
            .ok_or(E::RangeMismatch)?;
        if !matches!(node.shape,TypeShape::Range(integer) if integer==binding.integer)
            || binding.identity.type_arguments != [binding.integer]
            || !binding.identity.const_arguments.is_empty()
            || binding.identity.argument_order != [NominalArgumentV1::Type]
            || binding.factory_revision == 0
            || binding.contract.major == 0
        {
            return Err(E::RangeMismatch);
        }
        let Some(TypeShape::Scalar(kind)) = k
            .find(&request.graph.nodes, &binding.integer, |node| &node.id)?
            .map(|node| &node.shape)
        else {
            return Err(E::RangeMismatch);
        };
        if !super::graph::fixed_integer(*kind) {
            return Err(E::RangeMismatch);
        }
        let Some(TypeShape::Record { identity, fields }) = k
            .find(&request.graph.nodes, &binding.wire, |node| &node.id)?
            .map(|node| &node.shape)
        else {
            return Err(E::RangeMismatch);
        };
        if fields.len() != 4
            || !identity.type_arguments.is_empty()
            || !identity.const_arguments.is_empty()
            || !identity.argument_order.is_empty()
            || !k.equal(
                &identity.declaration.module,
                &binding.identity.declaration.module,
            )?
            || !k.equal(
                &binding.to_wire.module,
                &binding.identity.declaration.module,
            )?
            || !k.equal(
                &binding.from_wire.module,
                &binding.identity.declaration.module,
            )?
            || k.equal(&binding.to_wire, &binding.from_wire)?
            || binding.to_wire.kind != DeclarationKind::Function
            || binding.from_wire.kind != DeclarationKind::Function
        {
            return Err(E::RangeMismatch);
        }
        for (index, field) in fields.iter().enumerate() {
            k.unit()?;
            let expected = ["first", "count", "descending", "magnitude"][index];
            if !k
                .work
                .compare_bytes(field.name.as_bytes(), expected.as_bytes())
                .map_err(|_| E::Limit)?
                .is_eq()
                || !k
                    .work
                    .compare_bytes(field.wire_name.as_bytes(), expected.as_bytes())
                    .map_err(|_| E::Limit)?
                    .is_eq()
                || field.optional
                || field.visibility != Visibility::Private
            {
                return Err(E::RangeMismatch);
            }
            let expected = match index {
                0 => *kind,
                2 => ScalarKind::Bool,
                _ => ScalarKind::UInt64,
            };
            if !matches!(k.find(&request.graph.nodes,&field.ty,|node|&node.id)?.map(|node|&node.shape),Some(TypeShape::Scalar(actual))if *actual==expected)
            {
                return Err(E::RangeMismatch);
            }
        }
        for signature in [&binding.to_wire_signature, &binding.from_wire_signature] {
            k.unit()?;
            if !signature.type_parameters.is_empty()
                || !signature.const_parameters.is_empty()
                || !signature.codec_profile_parameters.is_empty()
                || signature.parameters.len() != 1
                || signature.parameters[0].ownership != Ownership::Value
                || signature.return_ownership != ReturnOwnership::Value
                || signature.call_mode != DeclCallMode::Sync
                || !signature.effects.is_empty()
            {
                return Err(E::RangeMismatch);
            }
        }
    }
    for node in &request.graph.nodes {
        k.unit()?;
        if matches!(node.shape, TypeShape::Range(_)) {
            let mut selected = false;
            for derive in &node.derives {
                k.unit()?;
                selected |= matches!(
                    derive.protocol.as_str(),
                    "Eq" | "Hash" | "StateData" | "Debug" | "Serializable"
                );
            }
            for codec in &request.codecs {
                k.unit()?;
                selected |= codec.root == node.id;
            }
            if selected
                && k.find(bindings, &node.id, |binding| &binding.range)?
                    .is_none()
            {
                return Err(E::RangeMismatch);
            }
        }
    }
    Ok(())
}
pub(in crate::semantic::target_resource) fn companion(
    resource: &TargetTypeResourceV1,
    bundle: &super::provenance::artifact_source::ArtifactSource<'_>,
    symbols: &super::provenance::artifacts::SymbolIndex<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<Option<RangeModuleApiV1>, E> {
    bindings(&resource.request, &resource.range_bindings, k)?;
    let Some(path) = &resource.range_companion else {
        if resource.range_bindings.is_empty() {
            return Ok(None);
        }
        return Err(E::RangeMismatch);
    };
    if resource.range_bindings.is_empty() {
        return Err(E::RangeMismatch);
    }
    let bytes = bundle.get(path, k)?.ok_or(E::RangeMismatch)?;
    let document =
        super::super::wire::codec::wire_parse::parse(bytes, k.work).map_err(|error| {
            if error == E::Limit {
                error
            } else {
                E::RangeMismatch
            }
        })?;
    let api = super::super::wire::codec::wire_read::Reader::new(document, k.work)?
        .decode::<RangeModuleApiV1>()
        .map_err(|error| {
            if error == E::Limit {
                error
            } else {
                E::RangeMismatch
            }
        })?;
    if api.ranges.len() != resource.range_bindings.len() {
        return Err(E::RangeMismatch);
    }
    for (range, binding) in api.ranges.iter().zip(&resource.range_bindings) {
        k.unit()?;
        if range.range != binding.range
            || !k.equal(&range.identity, &binding.identity)?
            || !k.equal(&range.protocol, &binding.contract)?
        {
            return Err(E::RangeMismatch);
        }
        let mut keys = Vec::new();
        keys.try_reserve_exact(range.operations.len())
            .map_err(|_| E::Limit)?;
        for operation in &range.operations {
            k.unit()?;
            if operation.role.is_codec() != operation.codec_identity.is_some() {
                return Err(E::RangeMismatch);
            }
            if let Some(identity) = &operation.codec_identity {
                let mut found = false;
                for projection in &resource.codec_projections {
                    k.unit()?;
                    if k.equal(&projection.identity, identity)?
                        && k.find(&projection.range_support, &range.range, |support| {
                            &support.range
                        })?
                        .is_some()
                    {
                        found = true;
                        break;
                    }
                }
                if identity.profile != CodecProfile::PortableJsonV1 || !found {
                    return Err(E::RangeMismatch);
                }
            }
            for (role, identity) in &keys {
                if operation.role == *role && k.equal(&operation.codec_identity, identity)? {
                    return Err(E::RangeMismatch);
                }
            }
            keys.push((operation.role, k.copy(&operation.codec_identity)?));
            let (_, symbol) = super::provenance::artifacts::symbol(symbols, &operation.target, k)
                .map_err(range_error)?;
            for requirement in &operation.helper_requirements {
                let selected = k
                    .find(
                        &resource.helper_requirements,
                        &requirement.contract_id,
                        |selected| &selected.contract_id,
                    )?
                    .ok_or(E::RangeMismatch)?;
                if !k.equal(selected, requirement)? {
                    return Err(E::RangeMismatch);
                }
            }
            for helper in &symbol.helpers {
                let selected = k
                    .find(&binding.helpers, &helper.contract_id, |required| {
                        &required.contract_id
                    })?
                    .ok_or(E::RangeMismatch)?;
                if !k.equal(&selected.revision, &helper.revision)?
                    || !k.contains(&selected.symbols, &helper.symbol)?
                {
                    return Err(E::RangeMismatch);
                }
            }
        }
        for role in [
            RangeOperationRoleV1::Equal,
            RangeOperationRoleV1::HashContribution,
            RangeOperationRoleV1::Debug,
        ] {
            if k.find(&range.operations, &role, |operation| &operation.role)?
                .is_none()
            {
                return Err(E::RangeMismatch);
            }
        }
        for projection in &resource.codec_projections {
            if k.find(&projection.range_support, &range.range, |support| {
                &support.range
            })?
            .is_some()
            {
                for role in [
                    RangeOperationRoleV1::CodecDerive,
                    RangeOperationRoleV1::CodecToJson,
                    RangeOperationRoleV1::CodecFromJson,
                ] {
                    let mut found = false;
                    for operation in &range.operations {
                        k.unit()?;
                        if operation.role == role {
                            if let Some(identity) = &operation.codec_identity {
                                if k.equal(identity, &projection.identity)? {
                                    found = true;
                                    break;
                                }
                            }
                        }
                    }
                    if !found {
                        return Err(E::RangeMismatch);
                    }
                }
            }
        }
    }
    Ok(Some(api))
}
fn range_error(error: E) -> E {
    if error == E::Limit {
        error
    } else {
        E::RangeMismatch
    }
}
