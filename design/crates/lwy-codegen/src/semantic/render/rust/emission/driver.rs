use super::emission;
use crate::semantic::render::rust::admission;
use crate::semantic::{
    render_control::*, request::*, target_resource::*, target_types::*, validate::*,
};

struct Continue;
impl RenderControlProbeV1 for Continue {
    fn poll(&self) -> RenderControlStateV1 {
        RenderControlStateV1::Continue
    }
}
/// Emit one ordinary public Rust package. This does not issue Source/body authority.
pub fn render_rust_v1(
    request: &TypeEmissionRequest,
    options: &TargetRenderOptionsV1,
    validation: &RenderValidationContext,
) -> Result<TargetTypesV1, RenderRejected> {
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    let run = || -> Result<TargetTypesV1, SourceTypeRenderErrorV1> {
        let mut owner = SourceTargetWorkV1::new(request, &control, None)?;
        let mut prepared = prepare_structural_target_type_view_with_work_v1(
            request, options, validation, &mut owner,
        )?;
        let result = prepared.with_checked_graph(
            |graph, k| {
                admission::validate(graph.request(), options, k).map_err(admission::rejected)?;
                emission::emit(graph.request(), options, k).map_err(admission::rejected)
            },
            |e| e,
        )?;
        drop(prepared);
        owner.poll()?;
        Ok(result.types)
    };
    run().map_err(|e| match e {
        SourceTypeRenderErrorV1::Rejected(e) => e,
        _ => admission::rejected(TargetResourceReadErrorV1::Limit),
    })
}

/// Emit actual Rust declaration spans and SDK calls on the caller's original Work.
/// This does not finalize generated Source factories or authenticate loaded code.
pub fn render_rust_emission_with_work_v1<'a>(
    request: &'a TypeEmissionRequest,
    options: &TargetRenderOptionsV1,
    validation: &RenderValidationContext,
    work: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<super::emission_ir::RustTargetEmissionV1<'a>, SourceTypeRenderErrorV1> {
    let mut prepared =
        prepare_structural_target_type_view_with_work_v1(request, options, validation, work)?;
    let output = prepared.with_checked_graph(
        |graph, k| {
            admission::validate(graph.request(), options, k).map_err(admission::rejected)?;
            emission::emit(graph.request(), options, k).map_err(admission::rejected)
        },
        |error| error,
    )?;
    drop(prepared);
    let namespace = &options.package.package.public_entry;
    work.admit_items(namespace.len() as u64 + 1)?;
    let mut entry = String::new();
    entry.try_reserve_exact(namespace.len()).map_err(|_| {
        SourceTypeRenderErrorV1::Rejected(admission::rejected(TargetResourceReadErrorV1::Limit))
    })?;
    entry.push_str(namespace);
    Ok(super::emission_ir::RustTargetEmissionV1 {
        entry,
        request,
        types: output.types,
        declarations: output.declarations,
        constructions: output.constructions,
        ordinary_factory: output.ordinary_factory,
        attempt: work.bind_identity()?,
    })
}
