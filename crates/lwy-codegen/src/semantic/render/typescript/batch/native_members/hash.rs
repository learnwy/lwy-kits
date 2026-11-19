//! Hash borrows the early admitted non-value relation, never a value image.
use super::super::super::{actual_signature, signature_plan::*};
use super::{
    contract,
    model::*,
    references, representations,
    shapes::{self, rejected},
};
use crate::semantic::{
    graph::*,
    render_control::SourceTypeRenderErrorV1,
    request::DeclType,
    target_resource::{DefinitionBodyV1, SourceTargetWorkV1, TargetResourceReadErrorV1 as E},
    target_types::*,
};

pub(in crate::semantic::render::typescript) fn derive<'a>(
    inputs: NativeMemberInputs<'a>,
    receiver: TypeId,
    member: Option<&str>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<NativeMemberPlan<'a>, SourceTypeRenderErrorV1> {
    owner.check(inputs.request, None)?;
    if member.is_some() {
        return owner.reject(rejected(E::ProjectionMismatch));
    }
    owner.with_wire(
        inputs.request,
        |k| {
            let node = k
                .find(&inputs.request.graph.nodes, &receiver, |n| &n.id)?
                .ok_or(E::MissingReference)?;
            let mut required = false;
            for derive in &node.derives {
                required |= k
                    .compare_bytes(derive.protocol.as_bytes(), b"Hash")?
                    .is_eq();
            }
        for collection in &inputs.request.graph.nodes {
            k.unit()?;
            required |= matches!(collection.shape, TypeShape::Map { key, .. } if key == receiver)
                || matches!(collection.shape, TypeShape::Set(element) if element == receiver);
        }
            if !required {
                return Err(E::ProjectionMismatch);
            }
            Ok(())
        },
        rejected,
    )?;
    let helper = contract::helper(inputs, "ValueProtocolBindingsV1", "hashContribution", owner)?;
    let issuer = contract::helper(inputs, "GeneratedModuleBinderV1", "internalHasher", owner)?;
    let registration = contract::helper(inputs, "GeneratedModuleBinderV1", "privateHash", owner)?;
    let declaration = &helper.declaration;
    if declaration.parameters.len() != 2
        || declaration.return_ownership != ReturnOwnership::Value
        || declaration
            .parameters
            .iter()
            .any(|p| p.ownership != Ownership::Borrow)
    {
        return owner.reject(rejected(E::ProjectionMismatch));
    }
    contract::receiver(
        declaration,
        receiver,
        2,
        ValueOperationRoleV1::HashInternal,
        inputs,
        owner,
    )?;
    let DeclType::Named { symbol, args } = &declaration.parameters[1].ty else {
        return owner.reject(rejected(E::ProjectionMismatch));
    };
    if !args.is_empty() {
        return owner.reject(rejected(E::ProjectionMismatch));
    }
    let (hasher, representation_contract) = inputs.view.with_checked_metadata(
        owner,
        |_, closure, _, k| {
            let mut found = None;
            for definition in &closure.definitions {
                k.unit()?;
                let DefinitionBodyV1::InternalHasherBorrow {
                    reference,
                    representation_contract,
                    argument_issuer,
                    ..
                } = &definition.body
                else {
                    continue;
                };
                let TargetTypeRefV1::Library {
                    declaration,
                    arguments,
                } = reference
                else {
                    return Err(E::ProjectionMismatch);
                };
                if !k.equal(declaration, symbol)? {
                    continue;
                }
                if found.is_some() {
                    return Err(E::DuplicateKey);
                }
                if !arguments.is_empty()
                    || !k.equal(
                        &argument_issuer.contract_id,
                        &issuer.requirement.contract_id,
                    )?
                    || !k.equal(&argument_issuer.revision, &issuer.requirement.revision)?
                    || !k.equal(&argument_issuer.symbol, &issuer.symbol_id)?
                {
                    return Err(E::HelperMismatch);
                }
                found = Some((reference, representation_contract));
            }
            found.ok_or(E::MissingReference)
        },
        rejected,
    )?;
    let unit = references::source(&declaration.returns, inputs, owner)?;
    if !shapes::scalar(unit, ScalarKind::Unit, inputs, owner)? {
        return owner.reject(rejected(E::ProjectionMismatch));
    }
    owner.admit_items(2)?;
    let mut parameters = Vec::new();
    if parameters.try_reserve_exact(2).is_err() {
        return owner.reject(rejected(E::Limit));
    }
    parameters.push(ParameterPlan {
        reference: ReferencePlan::Graph(receiver),
        ownership: Ownership::Borrow,
    });
    parameters.push(ParameterPlan {
        reference: ReferencePlan::Supplied(hasher),
        ownership: Ownership::Borrow,
    });
    let signature = actual_signature::materialize_plan(
        &SignaturePlan {
            parameters,
            returns: unit,
            return_ownership: ReturnOwnership::Value,
        },
        owner,
    )?;
    let recipe = NativeRecipe::Hash {
        hasher,
        unit,
        issuer,
        registration,
        representation_contract,
    };
    let representations = representations::bindings(inputs, recipe, receiver, owner)?;
    Ok(NativeMemberPlan {
        receiver,
        helper,
        recipe,
        signature,
        representations,
    })
}

pub(in crate::semantic::render::typescript) fn names<'a>(
    plans: &[NativeMemberPlan<'a>],
    names: &mut Vec<super::super::super::role_text::TypeName<'a>>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    for plan in plans {
        owner.unit()?;
        let NativeRecipe::Hash { hasher, .. } = plan.recipe else {
            continue;
        };
        let mut found = false;
        for name in names.iter() {
            found |= owner.with_wire(
                owner.request(),
                |k| k.equal(name.reference, hasher),
                rejected,
            )?;
        }
        if found {
            continue;
        }
        owner.admit_items(1)?;
        if names.try_reserve_exact(1).is_err() {
            return owner.reject(rejected(E::Limit));
        }
        names.push(super::super::super::role_text::TypeName {
            reference: hasher,
            local: "LwyInternalHasher",
        });
    }
    Ok(())
}
