//! Structural admission composes with the independently supplied original index.
use super::*;
use crate::semantic::{
    target_binding_plan::{TargetBindingReadErrorV1 as E, semantic_inputs::SemanticInputs},
    target_resource::{TargetResourceReadErrorV1 as R, wire::closed_wire::*},
};
const CONTENT: &str = "9c640c3f7aea61476dbb4d9a6174b5961eb3ee34aa87d80006c0d9c99e9c0367";
pub(in crate::semantic::target_binding_plan) fn minor(index: &[LeafDispositionV1]) -> u32 {
    u32::from(index.iter().any(|row| {
        matches!(
            row.disposition,
            LeafDispositionKindV1::AssociatedDeclarationTemplate { .. }
        )
    }))
}
fn origin<'a>(
    id: OriginId,
    inputs: &SemanticInputs<'a>,
    k: &mut Kernel<'_, '_>,
) -> Result<&'a OriginEntry, E> {
    let value = inputs
        .view
        .origins
        .find(id, k)?
        .ok_or(R::MissingReference)?;
    if value.source.is_none() || value.transform != OriginTransform::Source {
        return Err(E::IndexMismatch);
    }
    Ok(value)
}
fn definition(
    value: &BindingSourceDefinitionV1,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let entry = origin(value.declaration_origin, inputs, k)?;
    if !entry
        .symbol
        .as_ref()
        .map(|s| k.equal(s, &value.declaration))
        .transpose()?
        .unwrap_or(false)
    {
        return Err(E::IdentityMismatch);
    }
    if let Some(body) = value.body_origin {
        let body = origin(body, inputs, k)?;
        let source = entry.source.as_ref().ok_or(R::MissingReference)?;
        let actual = body.source.as_ref().ok_or(R::MissingReference)?;
        if !k.equal(&source.file, &actual.file)?
            || !k.equal(&source.revision, &actual.revision)?
            || !body
                .symbol
                .as_ref()
                .map(|s| k.equal(s, &value.declaration))
                .transpose()?
                .unwrap_or(false)
        {
            return Err(E::IdentityMismatch);
        }
    }
    Ok(())
}
fn template(
    value: &BindingSourceTemplateV1,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if !k.equal(&value.declaration, &value.definition.declaration)? {
        return Err(E::IdentityMismatch);
    }
    definition(&value.definition, inputs, k)?;
    if let Some(member) = &value.member {
        if !k.equal(&member.member, &value.declaration)?
            || !k.equal(&member.owner.module, &value.declaration.module)?
            || value.self_type.is_none()
        {
            return Err(E::IdentityMismatch);
        }
    } else if value.declaration.kind == DeclarationKind::Method || value.self_type.is_some() {
        return Err(E::IdentityMismatch);
    }
    let counts = [
        value.signature.type_parameters.len(),
        value.signature.const_parameters.len(),
        value.signature.codec_profile_parameters.len(),
    ];
    let groups = [
        &value.type_arguments,
        &value.length_arguments,
        &value.profile_arguments,
    ];
    if counts.iter().sum::<usize>() != value.formal_order.len() {
        return Err(E::SignatureMismatch);
    }
    for ((positions, count), kind) in groups.into_iter().zip(counts).zip([
        BindingArgumentKindV1::Type,
        BindingArgumentKindV1::Length,
        BindingArgumentKindV1::CodecProfile,
    ]) {
        if positions.len() != count {
            return Err(E::SignatureMismatch);
        }
        let mut prior = None;
        for position in positions {
            k.unit()?;
            if prior.is_some_and(|p| p >= *position)
                || value.formal_order.get(*position as usize) != Some(&kind)
            {
                return Err(E::SignatureMismatch);
            }
            prior = Some(*position);
        }
    }
    Ok(())
}
pub(in crate::semantic::target_binding_plan) fn validate_index(
    row: &LeafDispositionV1,
    raw: &BindingBuiltinInputV1<'_>,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let LeafDispositionKindV1::AssociatedDeclarationTemplate {
        association_contract,
        public,
        implementations,
        ..
    } = &row.disposition
    else {
        return Err(E::IndexMismatch);
    };
    // The expected index and package/profile selection are external inputs. The
    // selected extension has one supported revision, never a candidate-defined law.
    if !super::super::super::syntax::same(
        &association_contract.component,
        "lwy.app.target-declaration-association",
        k,
    )? || (
        association_contract.major,
        association_contract.minor,
        association_contract.patch,
    ) != (1, 0, 0)
        || !super::super::super::syntax::same(&association_contract.content.0, CONTENT, k)?
        || raw.static_only
        || implementations.is_empty()
    {
        return Err(E::IndexMismatch);
    }
    let mut selected = false;
    for resource in inputs.resources {
        k.unit()?;
        if super::super::super::syntax::same(
            &resource.path,
            "contracts/target-declaration-association-v1.md",
            k,
        )? {
            if selected || !k.equal(&resource.content, &association_contract.content)? {
                return Err(E::IndexMismatch);
            }
            selected = true;
        }
    }
    if !selected {
        return Err(R::MissingReference.into());
    }
    let BuiltinSourceRef::Symbol(source) = raw.source else {
        return Err(E::IndexMismatch);
    };
    // FRONT checks the exact original descriptor signature using its alias and
    // finite-numeric normalization. The independent expected index retains P's
    // full checked template; a raw finite signature is not that template.
    if !k.equal(source, &public.declaration)? || raw.signature.is_none() {
        return Err(E::SignatureMismatch);
    }
    template(public, inputs, k)?;
    if public.definition.body_origin.is_none() {
        return Err(E::IdentityMismatch);
    }
    k.canonical(implementations, |a| &a.implementation.declaration)?;
    for association in implementations {
        k.unit()?;
        let implementation = &association.implementation;
        template(implementation, inputs, k)?;
        if k.equal(&public.declaration, &implementation.declaration)?
            || !k.equal(
                &public.declaration.module,
                &implementation.declaration.module,
            )?
            || !k.equal(&association.semantics, raw.semantics)?
            || !sequence(&association.requirements, raw.requirements, k)?
            || association.paths.is_empty()
        {
            return Err(E::IdentityMismatch);
        }
        let attribute = origin(association.intrinsic_origin, inputs, k)?;
        let declaration = origin(implementation.definition.declaration_origin, inputs, k)?;
        let a = attribute.source.as_ref().ok_or(R::MissingReference)?;
        let d = declaration.source.as_ref().ok_or(R::MissingReference)?;
        if !k.equal(&a.file, &d.file)?
            || !k.equal(&a.revision, &d.revision)?
            || !attribute
                .symbol
                .as_ref()
                .map(|s| k.equal(s, &implementation.declaration))
                .transpose()?
                .unwrap_or(false)
        {
            return Err(E::IdentityMismatch);
        }
        for (path_index, path) in association.paths.iter().enumerate() {
            if path.is_empty() {
                return Err(E::IdentityMismatch);
            }
            for prior in &association.paths[..path_index] {
                if k.equal(path, prior)? {
                    return Err(R::DuplicateKey.into());
                }
            }
            let mut caller = &public.declaration;
            for (edge_index, edge) in path.iter().enumerate() {
                k.unit()?;
                definition(&edge.caller, inputs, k)?;
                if !k.equal(caller, &edge.caller.declaration)? || edge.caller.body_origin.is_none()
                {
                    return Err(E::IdentityMismatch);
                }
                if edge_index == 0 && !k.equal(&edge.caller, &public.definition)? {
                    return Err(E::IdentityMismatch);
                }
                let call = origin(edge.call_origin, inputs, k)?;
                let body = origin(
                    edge.caller.body_origin.ok_or(E::IdentityMismatch)?,
                    inputs,
                    k,
                )?;
                let c = call.source.as_ref().ok_or(R::MissingReference)?;
                let b = body.source.as_ref().ok_or(R::MissingReference)?;
                if !k.equal(&c.file, &b.file)?
                    || !k.equal(&c.revision, &b.revision)?
                    || c.range.start < b.range.start
                    || c.range.end > b.range.end
                {
                    return Err(E::IdentityMismatch);
                }
                for prior in &path[..edge_index] {
                    if k.equal(edge, prior)? {
                        return Err(R::DuplicateKey.into());
                    }
                }
                if let Some(member) = &edge.member {
                    if !k.equal(&member.member, &edge.callee)? {
                        return Err(E::IdentityMismatch);
                    }
                } else if edge.callee.kind == DeclarationKind::Method {
                    return Err(E::IdentityMismatch);
                }
                caller = &edge.callee;
            }
            let last = path.last().ok_or(E::IdentityMismatch)?;
            if !k.equal(caller, &implementation.declaration)?
                || !k.equal(&last.member, &implementation.member)?
            {
                return Err(E::IdentityMismatch);
            }
        }
    }
    Ok(())
}
pub(in crate::semantic::target_binding_plan) fn validate_instance<'a>(
    instance: &BindingInstanceV1,
    row: &'a LeafDispositionV1,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<&'a DeclSignature, E> {
    let LeafDispositionKindV1::AssociatedDeclarationTemplate {
        finite,
        implementations,
        ..
    } = &row.disposition
    else {
        return Err(E::IdentityMismatch);
    };
    match (finite, &instance.key.finite_call) {
        (None, FiniteCallV1::Ordinary) => {}
        (Some(DeclarationFiniteKindV1::SlotRequest), FiniteCallV1::SlotRequest(slot))
        | (Some(DeclarationFiniteKindV1::SlotCancel), FiniteCallV1::SlotCancel(slot))
            if slot.kind == DeclarationKind::Slot =>
        {
            k.find(inputs.view.declarations, slot, |d| &d.symbol)?
                .ok_or(R::MissingReference)?;
        }
        _ => return Err(E::IdentityMismatch),
    }
    let OperationIdentityV1::Declaration(symbol) = &instance.key.operation else {
        return Err(E::IdentityMismatch);
    };
    let association = k
        .find(implementations, symbol, |a| &a.implementation.declaration)?
        .ok_or(E::IdentityMismatch)?;
    let template = &association.implementation;
    if instance.visibility != template.visibility {
        return Err(E::IdentityMismatch);
    }
    let mut found = None;
    for declaration in inputs.declarations {
        k.unit()?;
        if k.equal(declaration.declaration, symbol)? && found.replace(declaration).is_some() {
            return Err(R::DuplicateKey.into());
        }
    }
    let input = found.ok_or(R::MissingReference)?;
    if !sequence(&template.formal_order, input.formal_order, k)?
        || !sequence(&template.type_arguments, input.type_arguments, k)?
        || !sequence(&template.length_arguments, input.length_arguments, k)?
        || !sequence(&template.profile_arguments, input.profile_arguments, k)?
        || !optional(template.self_type.as_ref(), input.self_type, k)?
    {
        return Err(E::SignatureMismatch);
    }
    Ok(&template.signature)
}

fn sequence<T: Wire>(a: &[T], b: &[T], k: &mut Kernel<'_, '_>) -> Result<bool, E> {
    if a.len() != b.len() {
        return Ok(false);
    }
    for (a, b) in a.iter().zip(b) {
        if !k.equal(a, b)? {
            return Ok(false);
        }
    }
    Ok(true)
}
fn optional<T: Wire>(a: Option<&T>, b: Option<&T>, k: &mut Kernel<'_, '_>) -> Result<bool, E> {
    match (a, b) {
        (Some(a), Some(b)) => Ok(k.equal(a, b)?),
        (None, None) => Ok(true),
        _ => Ok(false),
    }
}
