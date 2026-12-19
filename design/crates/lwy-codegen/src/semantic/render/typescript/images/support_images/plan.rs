use super::super::super::native_members::rejected;
use super::super::super::{
    native_members::{NativeMemberPlan, NativeRecipe},
    native_types::NativeType,
    signature_plan::ReferencePlan as R,
};
use super::model::*;
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    target_resource::{
        SourceTargetWorkV1, SupportTypeDefinitionV1, SupportTypeShapeV1 as S,
        TargetResourceReadErrorV1 as E,
    },
    target_types::TargetTypeRefV1,
};

fn index(
    reference: R<'_>,
    definitions: &[SupportTypeDefinitionV1],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Option<usize>, SourceTypeRenderErrorV1> {
    let R::Supplied(reference @ TargetTypeRefV1::Library { .. }) = reference else {
        return Ok(None);
    };
    owner.with_wire(
        owner.request(),
        |k| {
            let mut found = None;
            for (index, definition) in definitions.iter().enumerate() {
                k.unit()?;
                if k.equal(&definition.reference, reference)? {
                    if found.is_some() {
                        return Err(E::DuplicateKey);
                    }
                    found = Some(index);
                }
            }
            found.map(Some).ok_or(E::MissingReference)
        },
        rejected,
    )
}

fn mark(
    reference: R<'_>,
    definitions: &[SupportTypeDefinitionV1],
    kinds: &mut [SupportKind<'_>],
    pending: &mut Vec<usize>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    if let Some(index) = index(reference, definitions, owner)? {
        if matches!(kinds[index], SupportKind::Metadata) {
            kinds[index] = SupportKind::Stored;
            pending.push(index);
        }
    }
    Ok(())
}

#[cfg(test)]
pub(in crate::semantic::render::typescript) fn plan<'a>(
    definitions: &'a [SupportTypeDefinitionV1],
    names: &'a [SupportNames],
    graph: &[NativeType<'_>],
    native: &[NativeMemberPlan<'a>],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<SupportImage<'a>>, SourceTypeRenderErrorV1> {
    plan_with_codec_support(definitions, names, graph, native, &[], owner)
}

/// Codec support references come from independently selected actual operation signatures.
pub(in crate::semantic::render::typescript) fn plan_with_codec_support<'a>(
    definitions: &'a [SupportTypeDefinitionV1],
    names: &'a [SupportNames],
    graph: &[NativeType<'_>],
    native: &[NativeMemberPlan<'a>],
    codec_support: &[CodecSupport],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<SupportImage<'a>>, SourceTypeRenderErrorV1> {
    plan_impl(
        definitions,
        names,
        graph,
        native,
        codec_support,
        true,
        owner,
    )
}
pub(in crate::semantic::render::typescript) fn plan_for_codec_runtime<'a>(
    definitions: &'a [SupportTypeDefinitionV1],
    names: &'a [SupportNames],
    graph: &[NativeType<'_>],
    native: &[NativeMemberPlan<'a>],
    codec_support: &[CodecSupport],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<SupportImage<'a>>, SourceTypeRenderErrorV1> {
    plan_impl(
        definitions,
        names,
        graph,
        native,
        codec_support,
        false,
        owner,
    )
}
fn plan_impl<'a>(
    definitions: &'a [SupportTypeDefinitionV1],
    names: &'a [SupportNames],
    graph: &[NativeType<'_>],
    native: &[NativeMemberPlan<'a>],
    codec_support: &[CodecSupport],
    eager_nominals: bool,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<SupportImage<'a>>, SourceTypeRenderErrorV1> {
    if definitions.len() != names.len() {
        return owner.reject(rejected(E::ProjectionMismatch));
    }
    let count = definitions.len();
    owner.admit_items(
        (count as u64)
            .checked_mul(3)
            .ok_or_else(|| SourceTypeRenderErrorV1::Rejected(rejected(E::Limit)))?,
    )?;
    let mut kinds = Vec::new();
    let mut pending = Vec::new();
    let mut result = Vec::new();
    if kinds.try_reserve_exact(count).is_err()
        || pending.try_reserve_exact(count).is_err()
        || result.try_reserve_exact(count).is_err()
    {
        return owner.reject(rejected(E::Limit));
    }
    kinds.resize(count, SupportKind::Metadata);
    for (index, definition) in definitions.iter().enumerate() {
        owner.unit()?;
        if eager_nominals && matches!(definition.shape, S::Record { .. } | S::Enum { .. }) {
            kinds[index] = SupportKind::Stored;
            pending.push(index);
        }
    }
    for member in native {
        owner.unit()?;
        match member.recipe {
            NativeRecipe::Hash { unit, .. } => {
                mark(unit, definitions, &mut kinds, &mut pending, owner)?
            }
            NativeRecipe::Compare { order } => {
                mark(order, definitions, &mut kinds, &mut pending, owner)?
            }
            NativeRecipe::Debug {
                limits,
                text,
                error,
                result,
            } => {
                for reference in [limits, text, error, result] {
                    mark(reference, definitions, &mut kinds, &mut pending, owner)?;
                }
            }
            NativeRecipe::Tag { ordinal } => {
                mark(ordinal, definitions, &mut kinds, &mut pending, owner)?
            }
            NativeRecipe::OptionalProject {
                child,
                result,
                issuer,
            } => {
                let Some(index) = index(result, definitions, owner)? else {
                    return owner.reject(rejected(E::ProjectionMismatch));
                };
                let S::Option(value) = &definitions[index].shape else {
                    return owner.reject(rejected(E::ProjectionMismatch));
                };
                if !matches!(
                    kinds[index],
                    SupportKind::Metadata | SupportKind::OptionalResult { .. }
                ) {
                    return owner.reject(rejected(E::ProjectionMismatch));
                }
                kinds[index] = SupportKind::OptionalResult {
                    child: value,
                    issuer,
                };
                mark(child, definitions, &mut kinds, &mut pending, owner)?;
            }
            NativeRecipe::ResultProject {
                value,
                error,
                result,
                issuer,
            } => {
                let Some(index) = index(result, definitions, owner)? else {
                    return owner.reject(rejected(E::ProjectionMismatch));
                };
                let S::Result { ok, error: failure } = &definitions[index].shape else {
                    return owner.reject(rejected(E::ProjectionMismatch));
                };
                if !matches!(
                    kinds[index],
                    SupportKind::Metadata | SupportKind::HostResult { .. }
                ) {
                    return owner.reject(rejected(E::ProjectionMismatch));
                }
                kinds[index] = SupportKind::HostResult {
                    value: ok,
                    error: failure,
                    issuer,
                };
                for reference in [value, error] {
                    mark(reference, definitions, &mut kinds, &mut pending, owner)?;
                }
            }
        }
    }
    for selected in codec_support {
        for reference in [selected.bytes, selected.json] {
            owner.unit()?;
            if let CodecReference::Support(index) = reference {
                let Some(definition) = definitions.get(index) else {
                    return owner.reject(rejected(E::MissingReference));
                };
                mark(
                    R::Supplied(&definition.reference),
                    definitions,
                    &mut kinds,
                    &mut pending,
                    owner,
                )?;
            }
        }
    }
    while let Some(index) = pending.pop() {
        owner.unit()?;
        let mut visit = |reference| -> Result<(), SourceTypeRenderErrorV1> {
            if let Some(child) = index_of(reference, definitions, owner)? {
                if kinds[child].is_result_only() {
                    return owner.reject(rejected(E::ProjectionMismatch));
                }
            }
            mark(
                R::Supplied(reference),
                definitions,
                &mut kinds,
                &mut pending,
                owner,
            )
        };
        match &definitions[index].shape {
            S::Tuple(children) => {
                for child in children {
                    visit(child)?;
                }
            }
            S::Array { element, .. }
            | S::List(element)
            | S::Set(element)
            | S::Option(element)
            | S::Nullable(element)
            | S::Presence(element) => visit(element)?,
            S::Map { key, value }
            | S::Result {
                ok: key,
                error: value,
            }
            | S::Outcome {
                success: key,
                error: value,
            } => {
                visit(key)?;
                visit(value)?;
            }
            S::Record { fields, .. } => {
                for field in fields {
                    visit(&field.ty)?;
                }
            }
            S::Newtype { underlying, .. } => visit(underlying)?,
            _ => {}
        }
    }
    for (index, (definition, names)) in definitions.iter().zip(names).enumerate() {
        let mut kind = kinds[index];
        if matches!(kind, SupportKind::Stored) {
            if let Some(id) = super::aliases::graph_alias(definition, owner)? {
                super::super::super::native_types::find(id, graph, owner)?;
                kind = SupportKind::Alias(id);
            }
        }
        result.push(SupportImage {
            definition,
            names,
            kind,
        });
    }
    Ok(result)
}
fn index_of(
    reference: &TargetTypeRefV1,
    definitions: &[SupportTypeDefinitionV1],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Option<usize>, SourceTypeRenderErrorV1> {
    index(R::Supplied(reference), definitions, owner)
}
