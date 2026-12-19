//! Shared preparation, projection and final admission on the original work owner.
use super::{admission, emission, rejection};
use crate::semantic::{
    render_control::*,
    request::*,
    target_binding_plan::*,
    target_resource::{wire::closed_wire::Kernel, *},
    target_types::*,
    validate::*,
};
use TargetResourceReadErrorV1 as E;

pub(in crate::semantic::render::swift) fn ordinary(
    request: &TypeEmissionRequest,
    options: &TargetRenderOptionsV1,
    validation: &RenderValidationContext,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<TargetTypesV1, SourceTypeRenderErrorV1> {
    let mut prepared =
        prepare_structural_target_type_view_with_work_v1(request, options, validation, owner)?;
    prepared.with_checked_graph(
        |graph, k| {
            admission::validate(graph.request(), options, &[], k)?;
            emission::emit(graph.request(), options, &[], &[], k)
                .map(|output| output.types)
                .map_err(rejection::resource)
        },
        |error| error,
    )
}

pub(in crate::semantic::render::swift) fn source(
    request: &TypeEmissionRequest,
    options: &SourceTargetRenderOptionsV1<'_>,
    validation: &RenderValidationContext,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<SourceTargetTypesV1, SourceTypeRenderErrorV1> {
    owner.check(request, Some(&options.control))?;
    let assembly = TargetTypeAssemblyOptionsV1 {
        structural: options.structural,
        binding: options.binding,
        resource_inputs: options.resource_inputs,
        internal_hasher: options.internal_hasher,
    };
    let prepared = prepare_target_type_view_with_work_v1(request, &assembly, validation, owner)?;
    let range = owner.range_inputs()?;
    let (types, projection) = render(&prepared, &assembly, range.as_ref(), owner)?;
    let result = assemble_source_target_types_with_work_v1(
        request,
        &types,
        &projection,
        options,
        validation,
        owner,
    )?;
    drop(projection);
    drop(types);
    drop(prepared);
    owner.poll()?;
    Ok(result)
}

pub(in crate::semantic::render::swift) fn prepare_declarations(
    request: &TypeEmissionRequest,
    options: &SourceTargetRenderOptionsV1<'_>,
    validation: &RenderValidationContext,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<PreparedTargetTypesV1, SourceTypeRenderErrorV1> {
    owner.check(request, Some(&options.control))?;
    let assembly = TargetTypeAssemblyOptionsV1 {
        structural: options.structural,
        binding: options.binding,
        resource_inputs: options.resource_inputs,
        internal_hasher: options.internal_hasher,
    };
    let plan = prepare_target_type_view_with_work_v1(request, &assembly, validation, owner)?;
    let range = owner.range_inputs()?;
    let (types, projection) = render(&plan, &assembly, range.as_ref(), owner)?;
    let output = prepare_target_types_with_work_v1(
        request,
        &types,
        &projection,
        &assembly,
        validation,
        owner,
    )?;
    owner.poll()?;
    Ok(output)
}

pub(in crate::semantic::render::swift) fn bound(
    context: &TargetBindingPreContextV1<'_>,
    candidate: &TargetBindingPlanV1,
    generated: Option<&GeneratedBodyPreInputsV1<'_>>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<TargetBoundTypesV1, SourceTypeRenderErrorV1> {
    owner.check(context.request, None)?;
    let prepared = prepare_target_binding_plan_with_work_v1(candidate, context, owner)?;
    if let Some(body) = generated {
        prepared.validate_generated_pre_inputs_with_work_v1(body, owner)?;
        return owner.reject(rejection::missing(
            "APP ordinary module registration is available; generated named-wrapper result plans, concrete argument/affine plans and Source body/image/continuation joins are still required", None));
    }
    let view = prepared.read_with_work(owner)?;
    if !view.plan.instances.is_empty() {
        return owner.reject(rejection::missing(
            "APP registered C-first entry foundation exists; selected instances require exact generated value result/argument plans and their actual defining-module associations", None));
    }
    let options = TargetTypeAssemblyOptionsV1 {
        structural: context.structural,
        binding: context.binding,
        resource_inputs: context.resource_inputs,
        internal_hasher: context.internal_hasher,
    };
    let range = owner.range_inputs()?;
    let (mut types, projection) = render(view.types, &options, range.as_ref(), owner)?;
    let plan_artifact = prepared.plan_artifact_with_work_v1(owner)?;
    owner.admit_items(1)?;
    types
        .rendered
        .files
        .try_reserve_exact(1)
        .map_err(|_| SourceTypeRenderErrorV1::Rejected(rejection::resource(E::Limit)))?;
    types.rendered.files.push(plan_artifact);
    let assembly = prepare_target_types_with_work_v1(
        context.request,
        &types,
        &projection,
        &options,
        context.validation,
        owner,
    )?;
    let finalized = finalize_target_bound_types_with_work_v1(&prepared, &assembly, &[], owner)?;
    drop(assembly);
    drop(projection);
    drop(types);
    drop(prepared);
    publish_target_bound_types_with_work_v1(finalized, owner)
}

fn render(
    prepared: &PreparedTargetTypeViewV1,
    options: &TargetTypeAssemblyOptionsV1<'_>,
    range: Option<&RangeRenderInputsV1<'_>>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(TargetTypesV1, TargetResourceProjectionV1), SourceTypeRenderErrorV1> {
    prepared.with_checked_metadata(
        owner,
        |request, closure, layouts, k| {
            admission::validate(
                request,
                options.structural,
                &options.resource_inputs.support_types,
                k,
            )
            .map_err(rejection::PreparedError::from)?;
            let emitted = emission::emit(
                request,
                options.structural,
                &options.resource_inputs.support_types,
                range.map_or(&[], |range| range.bindings),
                k,
            )?;
            let projection = projection(&emitted, closure, layouts, options.binding, range, k)?;
            Ok::<_, rejection::PreparedError>((emitted.types, projection))
        },
        rejection::prepared,
    )
}

fn projection(
    emission: &emission::Emission,
    closure: &TargetDefinitionClosureV1,
    layouts: &[FrameLayoutV1],
    binding: &TargetRequestBindingV1,
    range: Option<&RangeRenderInputsV1<'_>>,
    k: &mut Kernel<'_, '_>,
) -> Result<TargetResourceProjectionV1, E> {
    k.admit_items(emission.types.api.operations.len() as u64)?;
    let mut operation_links = Vec::new();
    operation_links
        .try_reserve_exact(emission.types.api.operations.len())
        .map_err(|_| E::Limit)?;
    for (index, operation) in emission.types.api.operations.iter().enumerate() {
        k.unit()?;
        let definition = k
            .find(&closure.type_map, &operation.type_id, |entry| {
                &entry.type_id
            })?
            .ok_or(E::MissingReference)?
            .definition;
        let mut symbol = None;
        for (index, span) in emission.spans.iter().enumerate() {
            k.unit()?;
            if k.equal(&span.target, &operation.target)? {
                symbol = Some(u32::try_from(index).map_err(|_| E::Limit)?);
                break;
            }
        }
        operation_links.push(OperationLinkV1 {
            operation: u32::try_from(index).map_err(|_| E::Limit)?,
            definition,
            codec_identity: None,
            symbol: symbol.ok_or(E::SymbolMismatch)?,
        });
    }
    Ok(TargetResourceProjectionV1 {
        binding: k.copy(binding)?,
        declarations: k.copy(&closure.declarations)?,
        definitions: k.copy(&closure.definitions)?,
        type_map: k.copy(&closure.type_map)?,
        layouts: copy_slice(layouts, k)?,
        operation_links,
        symbol_bindings: k.copy(&emission.spans)?,
        helper_imports: vec![],
        codec_projections: match range {
            Some(range) => copy_slice(range.codecs, k)?,
            None => vec![],
        },
        range_bindings: match range {
            Some(range) => copy_slice(range.bindings, k)?,
            None => vec![],
        },
        range_companion: None,
    })
}

fn copy_slice<T: crate::semantic::target_resource::wire::closed_wire::Wire>(
    values: &[T],
    k: &mut Kernel<'_, '_>,
) -> Result<Vec<T>, E> {
    k.admit_items(values.len() as u64)?;
    let mut result = Vec::new();
    result
        .try_reserve_exact(values.len())
        .map_err(|_| E::Limit)?;
    for value in values {
        k.unit()?;
        result.push(k.copy(value)?);
    }
    Ok(result)
}
