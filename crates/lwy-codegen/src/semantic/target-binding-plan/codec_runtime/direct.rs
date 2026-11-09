//! Preserve the existing strict direct adapter checks inside a V2 selection.
use super::*;
use crate::semantic::{
    target_binding_plan::{
        GeneratedBodyAdapterInputV1, GeneratedBodyRepresentationInputV1,
        TargetBindingReadErrorV1 as E, generated_body, semantic_inputs::SemanticInputs,
    },
    target_resource::{TargetResourceReadErrorV1 as R, closed_wire::*},
};

/// Validate both approved direct sets without manufacturing synthetic V1 bindings.
pub(in crate::semantic::target_binding_plan) fn approved_direct<'a>(
    body: &GeneratedBodyPreInputsV2<'a>,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<Vec<GeneratedBodyRepresentationInputV1<'a>>, E> {
    let count = body
        .wrappers
        .len()
        .checked_add(body.helpers.len())
        .and_then(|n| n.checked_add(body.representations.len()))
        .ok_or(R::Limit)?;
    k.admit_items(u64::try_from(count).map_err(|_| R::Limit)?)?;
    let mut wrappers: Vec<GeneratedBodyAdapterInputV1<'_>> = Vec::new();
    let mut helpers: Vec<GeneratedBodyAdapterInputV1<'_>> = Vec::new();
    let mut representations: Vec<GeneratedBodyRepresentationInputV1<'_>> = Vec::new();
    wrappers
        .try_reserve_exact(body.wrappers.len())
        .map_err(|_| R::Limit)?;
    helpers
        .try_reserve_exact(body.helpers.len())
        .map_err(|_| R::Limit)?;
    representations
        .try_reserve_exact(body.representations.len())
        .map_err(|_| R::Limit)?;
    for item in body.wrappers {
        k.unit()?;
        match item {
            GeneratedBodyAdapterInputV2::DirectV1(value) => wrappers.push(*value),
            GeneratedBodyAdapterInputV2::CodecV1(value) => {
                if !k.contains(&body.codec_runtime.bindings, *value)? {
                    return Err(R::HelperMismatch.into());
                }
            }
        }
    }
    for item in body.helpers {
        k.unit()?;
        match item {
            GeneratedBodyAdapterInputV2::DirectV1(value) => helpers.push(*value),
            GeneratedBodyAdapterInputV2::CodecV1(value) => {
                if !k.contains(&body.codec_runtime.bindings, *value)? {
                    return Err(R::HelperMismatch.into());
                }
            }
        }
    }
    for item in body.representations {
        k.unit()?;
        match item {
            GeneratedBodyRepresentationInputV2::DirectV1(value) => representations.push(*value),
            GeneratedBodyRepresentationInputV2::CodecV1(value) => {
                if !k.contains(&body.codec_runtime.representations, *value)? {
                    return Err(R::HelperMismatch.into());
                }
            }
        }
    }
    for wrapper in &wrappers {
        generated_body::validate_direct_adapter(
            *wrapper,
            &wrappers,
            body.contracts,
            &representations,
            inputs,
            k,
        )?;
    }
    for helper in &helpers {
        generated_body::validate_direct_adapter(
            *helper,
            &helpers,
            body.contracts,
            &representations,
            inputs,
            k,
        )?;
    }
    Ok(representations)
}
