//! Prove a checked source call's representation pair without declaring a native factory.
use super::*;
use crate::semantic::{
    graph::TypeShape,
    request::{DeclArgument, DeclType},
    target_binding_plan::{semantic_inputs::SemanticInputs, *},
    target_resource::TargetResourceReadErrorV1 as R,
    target_types::TargetTypeRefV1,
};

/// Only the native owners whose values the body adapter converts may change
/// representation. Their declarations remain the original frozen source types.
fn position(
    logical: &DeclType,
    source: &TargetTypeRefV1,
    native: &TargetTypeRefV1,
    owner: CodecRepresentationOwnerV1,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), TargetBindingReadErrorV1> {
    crate::semantic::target_binding_plan::projection::matches(logical, source, inputs, k)?;
    match owner {
        CodecRepresentationOwnerV1::EncodeLimits
        | CodecRepresentationOwnerV1::DecodeLimits
        | CodecRepresentationOwnerV1::EncodeError
        | CodecRepresentationOwnerV1::DecodeError => {
            let DeclType::Named { symbol, args } = logical else {
                return Err(R::ProjectionMismatch.into());
            };
            let TargetTypeRefV1::Library {
                declaration,
                arguments,
            } = native
            else {
                return Err(R::ProjectionMismatch.into());
            };
            if !matches!(source, TargetTypeRefV1::Graph(_))
                || !args.is_empty()
                || !arguments.is_empty()
                || !k.equal(symbol, declaration)?
            {
                return Err(R::ProjectionMismatch.into());
            }
        }
        CodecRepresentationOwnerV1::Codec
        | CodecRepresentationOwnerV1::Value
        | CodecRepresentationOwnerV1::Bytes => {
            if !k.equal(source, native)? {
                return Err(R::ProjectionMismatch.into());
            }
        }
        _ => return Err(R::ProjectionMismatch.into()),
    }
    Ok(())
}

pub(in crate::semantic::target_binding_plan) fn check(
    source: &BindingOperationInputV1<'_>,
    binding: &CodecImplementationBindingV1,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), TargetBindingReadErrorV1> {
    let canonical = crate::semantic::target_binding_plan::key::canonical(source.key, k)?;
    let key = canonical.get();
    let signature =
        crate::semantic::target_binding_plan::key::normalized_signature(source.signature, k)?;
    if !matches!(
        binding.recipe,
        CodecImplementationRecipeV1::DynamicFamily {
            role: CodecRuntimeRoleV1::Encode | CodecRuntimeRoleV1::Decode
        }
    ) || !matches!(source.key.finite_call, FiniteCallV1::Ordinary)
        || !k.equal(signature.get(), &key.signature)?
    {
        return Err(R::ProjectionMismatch.into());
    }
    super::dynamic::source(source.leaf, key, binding, inputs, k)?;
    let CodecSourceOperationV1::Helper { declaration, .. } = &binding.source else {
        return Err(R::HelperMismatch.into());
    };
    let OperationIdentityV1::Declaration(symbol) = &key.operation else {
        return Err(R::ProjectionMismatch.into());
    };
    let declared = k
        .find(inputs.view.declarations, symbol, |row| &row.symbol)?
        .ok_or(R::MissingReference)?;
    let crate::semantic::target_resource::DeclarationBodyV1::Callable { signature } =
        &declared.body
    else {
        return Err(R::ProjectionMismatch.into());
    };
    if !k.equal(signature, declaration)? {
        return Err(R::ProjectionMismatch.into());
    }
    let mut original = None;
    for input in inputs.declarations {
        k.unit()?;
        if k.equal(input.declaration, symbol)? && original.replace(input).is_some() {
            return Err(R::DuplicateKey.into());
        }
    }
    crate::semantic::target_binding_plan::declarations::instantiate(
        declaration,
        key,
        original.ok_or(R::MissingReference)?,
        source.leaf,
        k,
    )?;
    if source.parameters.len() != source.signature.parameters.len()
        || source.parameters.len() != binding.signature.parameters.len()
        || source.signature.return_ownership != binding.signature.return_ownership
    {
        return Err(R::ProjectionMismatch.into());
    }
    for (index, ((logical, actual), native)) in source
        .signature
        .parameters
        .iter()
        .zip(source.parameters)
        .zip(&binding.signature.parameters)
        .enumerate()
    {
        k.unit()?;
        if logical.ownership != actual.ownership || actual.ownership != native.ownership {
            return Err(R::ProjectionMismatch.into());
        }
        let representation = binding
            .representations
            .get(index)
            .ok_or(R::MissingReference)?;
        position(
            &logical.ty,
            &actual.r#type,
            &native.r#type,
            representation.owner,
            inputs,
            k,
        )?;
    }
    crate::semantic::target_binding_plan::projection::matches(
        &source.signature.returns,
        source.result,
        inputs,
        k,
    )?;
    let DeclType::Named { symbol, args } = &source.signature.returns else {
        return Err(R::ProjectionMismatch.into());
    };
    let [
        DeclArgument::Type(success_type),
        DeclArgument::Type(failure_type),
    ] = args.as_slice()
    else {
        return Err(R::ProjectionMismatch.into());
    };
    if !k.equal(symbol, inputs.result)? {
        return Err(R::ProjectionMismatch.into());
    }
    let TargetTypeRefV1::Graph(result) = source.result else {
        return Err(R::ProjectionMismatch.into());
    };
    let node = k
        .find(&inputs.view.request.graph.nodes, result, |node| &node.id)?
        .ok_or(R::MissingReference)?;
    let TypeShape::Result { ok, error } = node.shape else {
        return Err(R::ProjectionMismatch.into());
    };
    let TargetTypeRefV1::Library {
        declaration,
        arguments,
    } = &binding.signature.returns
    else {
        return Err(R::ProjectionMismatch.into());
    };
    let [success, failure] = arguments.as_slice() else {
        return Err(R::ProjectionMismatch.into());
    };
    if !k.equal(declaration, symbol)? {
        return Err(R::ProjectionMismatch.into());
    }
    let representations = binding
        .representations
        .get(source.parameters.len()..)
        .ok_or(R::MissingReference)?;
    let [_, success_representation, failure_representation] = representations else {
        return Err(R::ProjectionMismatch.into());
    };
    position(
        success_type,
        &TargetTypeRefV1::Graph(ok),
        success,
        success_representation.owner,
        inputs,
        k,
    )?;
    position(
        failure_type,
        &TargetTypeRefV1::Graph(error),
        failure,
        failure_representation.owner,
        inputs,
        k,
    )?;
    let Some(receiver) = source.parameters.first() else {
        return Err(R::ProjectionMismatch.into());
    };
    let TargetTypeRefV1::Graph(receiver) = receiver.r#type else {
        return Err(R::ProjectionMismatch.into());
    };
    let node = k
        .find(&inputs.view.request.graph.nodes, &receiver, |node| &node.id)?
        .ok_or(R::MissingReference)?;
    if !matches!(node.shape, TypeShape::Codec { value, profile }
        if value == binding.value && profile == binding.profile)
    {
        return Err(R::ProjectionMismatch.into());
    }
    Ok(())
}
