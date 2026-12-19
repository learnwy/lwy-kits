//! Actual operation ABI comes from the selected typed port, before expected-link matching.
use super::super::super::native_members::{self, NativeMemberInputs, NativeMemberPlan};
use crate::semantic::render::typescript::package::core::{model::*, placements};
use crate::semantic::{
    graph::*,
    render_control::SourceTypeRenderErrorV1,
    symbol::EmittedSymbol,
    target_binding_plan::*,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as E},
    target_types::*,
};

pub(in crate::semantic::render::typescript::package) fn generated<'a>(
    body: crate::semantic::render::typescript::package::core::body::Body<'_, '_>,
    options: &TargetRenderOptionsV1,
    draft: &mut Draft,
    native_inputs: NativeMemberInputs<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<NativeMemberPlan<'a>>, SourceTypeRenderErrorV1> {
    let request = owner.request();
    draft.parts().0.api.operations = reserve(body.len(), owner)?;
    draft.codec_requests = reserve(body.len(), owner)?;
    let mut native = reserve(body.len(), owner)?;
    for definition in body.definitions() {
        owner.unit()?;
        let (type_id, role, requested_member, codec_index) = match definition.entry {
            GeneratedBodyEntryV1::TypeOperation {
                type_id,
                role,
                member,
            } => (type_id, role, member, None),
            GeneratedBodyEntryV1::CodecOperation {
                type_id,
                role,
                identity,
            } => {
                if !role.is_codec() {
                    return owner.reject(rejected(E::ProjectionMismatch));
                }
                let index = owner.with_wire(
                    request,
                    |k| {
                        let mut found = None;
                        for (index, codec) in request.codecs.iter().enumerate() {
                            k.unit()?;
                            if codec.root == type_id && k.equal(&codec.identity, identity)? {
                                if found.is_some() {
                                    return Err(E::DuplicateKey);
                                }
                                found = Some(index);
                            }
                        }
                        found.ok_or(E::MissingReference)
                    },
                    rejected,
                )?;
                (type_id, role, None, Some(index))
            }
            GeneratedBodyEntryV1::Binding { .. } => continue,
        };
        let codec_member = if codec_index.is_some() && role != ValueOperationRoleV1::CodecValue {
            Some(owner.with_wire(
                request,
                |k| {
                    super::super::super::names::indexed(
                        "codec_",
                        codec_index.ok_or(E::MissingReference)?,
                        k,
                    )
                },
                rejected,
            )?)
        } else {
            None
        };
        let member = requested_member.or(codec_member.as_deref());
        // The expected definition signature never supplies the actual ABI. The
        // selected public helper's typed projection is independently admitted.
        let planned = native_members::derive(native_inputs, type_id, role, member, owner)?;
        let constant;
        let signature = if let Some(plan) = &planned {
            let helper = definition.ports.direct_helper()?;
            let GeneratedBodySignatureV1::TypeOperation(expected) = definition.signature else {
                return owner.reject(rejected(E::ProjectionMismatch));
            };
            let GeneratedBodySignatureV1::TypeOperation(helper_signature) = helper.signature else {
                return owner.reject(rejected(E::ProjectionMismatch));
            };
            owner.with_wire(
                request,
                |k| {
                    if !k.equal(helper_signature, plan.signature.read())?
                        || !k.equal(helper.binding, plan.helper)?
                        || !k.equal(expected, plan.signature.read())?
                    {
                        return Err(E::ProjectionMismatch);
                    }
                    Ok(())
                },
                rejected,
            )?;
            native_members::check_representations(plan, definition.ports.direct_wrapper()?, owner)?;
            native_members::check_representations(plan, helper, owner)?;
            plan.signature.read()
        } else {
            match definition.ports.len() {
                0 => {
                    let unit = owner.with_wire(request, |k| {
                    let node = k.find(&request.graph.nodes, &type_id, |node| &node.id)?.ok_or(E::MissingReference)?;
                    Ok(role == ValueOperationRoleV1::Make && member.is_none() &&
                        (matches!(node.shape, TypeShape::Scalar(ScalarKind::Unit)) || matches!(&node.shape, TypeShape::Tuple(elements) if elements.is_empty())))
                }, rejected)?;
                    if !unit {
                        return owner.reject(rejected(E::HelperMismatch));
                    }
                    constant = ConcreteTargetSignatureV1 {
                        context: TargetContextV1::Call,
                        parameters: vec![],
                        returns: TargetTypeRefV1::Graph(type_id),
                        return_ownership: ReturnOwnership::Value,
                        convention: TargetConventionV1::Leaf,
                    };
                    &constant
                }
                1 => {
                    let GeneratedBodySignatureV1::TypeOperation(signature) =
                        definition.ports.signature()?
                    else {
                        return owner.reject(rejected(E::ProjectionMismatch));
                    };
                    signature
                }
                _ => return owner.reject(rejected(E::HelperMismatch)),
            }
        };
        let [registered, compiler] = definition.member_path else {
            return owner.reject(rejected(E::SymbolMismatch));
        };
        if !owner
            .compare_bytes(compiler.as_bytes(), b"compiler")?
            .is_eq()
        {
            return owner.reject(rejected(E::SymbolMismatch));
        }
        let path = placements::factory_path(definition.factory, options, owner)?;
        owner.with_wire(
            request,
            |k| {
                k.find(&request.graph.nodes, &type_id, |node| &node.id)?
                    .ok_or(E::MissingReference)?;
                let mut ownership = Vec::new();
                k.admit_items(signature.parameters.len() as u64)
                    .map_err(|_| E::Limit)?;
                ownership
                    .try_reserve_exact(signature.parameters.len())
                    .map_err(|_| E::Limit)?;
                for parameter in &signature.parameters {
                    k.unit()?;
                    ownership.push(parameter.ownership);
                }
                let visibility = super::visibility::operation(request, type_id, role, member, k)?;
                let member = match member {
                    Some(member) => Some(super::super::super::names::own_text(member, k)?),
                    None => None,
                };
                let target = EmittedSymbol {
                    module: k.copy(&definition.factory.module)?,
                    name: k.copy(registered)?,
                    artifact: path,
                };
                // The recursive signature is copied last and immediately adopted.
                let signature = k.copy(signature)?;
                let return_ownership = signature.return_ownership;
                draft.parts().0.api.operations.push(TypeOperationV1 {
                    type_id,
                    role,
                    member,
                    target,
                    signature,
                    visibility,
                    ownership,
                    return_ownership,
                });
                Ok(())
            },
            rejected,
        )?;
        draft.codec_requests.push(codec_index);
        if role == ValueOperationRoleV1::CodecValue {
            draft.parts().0.api.minor = 1;
        }
        if let Some(plan) = planned {
            native.push(plan);
        }
    }
    Ok(native)
}
