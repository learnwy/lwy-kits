use super::{
    KotlinRangeDebugSupportV1, debug_support, emission, emission_ir::KotlinTargetEmissionV1,
    package,
};
use crate::semantic::{
    graph::OriginId, render_control::*, request::*, target_resource::*, target_types::*,
    validate::*,
};

struct Continue;

impl RenderControlProbeV1 for Continue {
    fn poll(&self) -> RenderControlStateV1 {
        RenderControlStateV1::Continue
    }
}

pub(super) fn reject(
    issue: ValidationIssue,
    code: RenderRejectCode,
    message: &str,
    origin: Option<OriginId>,
) -> RenderRejected {
    RenderRejected {
        code,
        issue,
        diagnostics: vec![RenderDiagnostic {
            code: "render.kotlin.jvm17".into(),
            severity: Severity::Error,
            message: message.into(),
            origin,
            related: vec![],
        }],
    }
}

pub(super) fn wire_error(error: TargetResourceReadErrorV1) -> RenderRejected {
    if error == TargetResourceReadErrorV1::Limit {
        return reject(
            ValidationIssue::Steps,
            RenderRejectCode::Limit,
            "Kotlin renderer budget exhausted",
            None,
        );
    }
    reject(
        ValidationIssue::Symbol,
        RenderRejectCode::ContractMismatch,
        "Invalid Kotlin package, symbol or artifact contract",
        None,
    )
}

/// Emit the admitted ordinary Kotlin/JVM17 subset through public APP Core.
/// The result contains source and a library recipe, with no Source or generated-body authority.
pub fn render_kotlin_v1(
    request: &TypeEmissionRequest,
    options: &TargetRenderOptionsV1,
    validation: &RenderValidationContext,
) -> Result<TargetTypesV1, RenderRejected> {
    structural(|control| {
        let mut work = SourceTargetWorkV1::new(request, control, None)?;
        render(request, options, validation, None, false, None, &mut work)
    })
    .map(|result| result.types)
}

/// Emit actual Kotlin declarations and retain their physical ABI on the original target Work.
/// This is ordinary emission evidence, not generated-factory or loaded-code authority.
pub fn render_kotlin_emission_with_work_v1<'a>(
    request: &'a TypeEmissionRequest,
    options: &TargetRenderOptionsV1,
    validation: &RenderValidationContext,
    work: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<KotlinTargetEmissionV1<'a>, SourceTypeRenderErrorV1> {
    let result = render(request, options, validation, None, true, None, work)?;
    Ok(KotlinTargetEmissionV1::new(
        request,
        result.types,
        result.package,
        result.declarations,
        result.owners,
        result.callables,
        work.bind_identity()?,
    ))
}

/// Emit actual Kotlin type/operation declarations for the original selected factory profile.
/// The checked body writer still supplies setup, bodies, independent requirements and finalization.
pub fn render_kotlin_factory_types_with_work_v1<'a>(
    request: &'a TypeEmissionRequest,
    options: &TargetRenderOptionsV1,
    validation: &RenderValidationContext,
    input: &package::KotlinFactoryTypesInputV1<'_>,
    work: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<KotlinTargetEmissionV1<'a>, SourceTypeRenderErrorV1> {
    let result = render(request, options, validation, None, true, Some(input), work)?;
    let mut emission = KotlinTargetEmissionV1::new(
        request,
        result.types,
        result.package,
        result.declarations,
        result.owners,
        result.callables,
        work.bind_identity()?,
    );
    emission.retain_factory_selection(&options.package, input, work)?;
    Ok(emission)
}

/// Emit ordinary Kotlin/JVM17 Range values from an approved structural Range attachment.
pub fn render_kotlin_range_v1(
    range: &ValidatedRangeRequestV1<'_>,
    options: &TargetRenderOptionsV1,
) -> Result<TargetTypesV1, RenderRejected> {
    render_range(range, options, None)
}

/// Emit ordinary Range Debug using the exact caller-approved standard declaration and graph support.
pub fn render_kotlin_range_debug_v1(
    range: &ValidatedRangeRequestV1<'_>,
    options: &TargetRenderOptionsV1,
    support: &KotlinRangeDebugSupportV1<'_>,
) -> Result<TargetTypesV1, RenderRejected> {
    render_range(range, options, Some(support))
}

fn render_range(
    range: &ValidatedRangeRequestV1<'_>,
    options: &TargetRenderOptionsV1,
    debug: Option<&KotlinRangeDebugSupportV1<'_>>,
) -> Result<TargetTypesV1, RenderRejected> {
    structural(|control| {
        let mut work = SourceTargetWorkV1::from_structural_range(range, control)?;
        let input = work.range_inputs()?.ok_or_else(|| {
            SourceTypeRenderErrorV1::Rejected(wire_error(TargetResourceReadErrorV1::RangeMismatch))
        })?;
        render(
            input.request,
            options,
            input.validation,
            debug,
            false,
            None,
            &mut work,
        )
    })
    .map(|result| result.types)
}

fn structural<T>(
    run: impl FnOnce(&SourceRenderControlV1<'_>) -> Result<T, SourceTypeRenderErrorV1>,
) -> Result<T, RenderRejected> {
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    run(&control).map_err(|error| match error {
        SourceTypeRenderErrorV1::Rejected(rejected) => rejected,
        _ => wire_error(TargetResourceReadErrorV1::Limit),
    })
}

fn render(
    request: &TypeEmissionRequest,
    options: &TargetRenderOptionsV1,
    validation: &RenderValidationContext,
    debug: Option<&KotlinRangeDebugSupportV1<'_>>,
    record_ir: bool,
    factory: Option<&package::KotlinFactoryTypesInputV1<'_>>,
    work: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<emission::Emission, SourceTypeRenderErrorV1> {
    let range = work.range_inputs()?;
    let result =
        prepare_structural_target_type_view_with_work_v1(request, options, validation, work)?
            .with_checked_graph(
                |graph, kernel| {
                    let request = graph.request();
                    admit(request, options, range.is_some(), factory.is_some())?;
                    let requirements = debug.map_or(&[][..], |support| support.builtin.requirements);
                    let debug = debug.map(|support| {
                        let attached = range.as_ref().ok_or(TargetResourceReadErrorV1::RangeMismatch)?;
                        debug_support::admit(attached, support, &options.package, kernel)
                    }).transpose().map_err(|error| {
                        if error == TargetResourceReadErrorV1::Limit { return wire_error(error); }
                        if error == TargetResourceReadErrorV1::HelperMismatch {
                            return reject(ValidationIssue::Helper, RenderRejectCode::ContractMismatch,
                                "Kotlin Range Debug helper requirement or selected APP port differs from independent profile approval", None);
                        }
                        reject(ValidationIssue::Symbol, RenderRejectCode::ContractMismatch,
                            "Kotlin Range Debug support differs from the approved FMT/debug declaration or graph", None)
                    })?;
                    if let Some(factory) = factory {
                        package::validate_factory(request, &options.package, factory, kernel).map_err(wire_error)?;
                    } else {
                        package::validate(request, &options.package, debug, kernel).map_err(wire_error)?;
                    }
                    emission::emit(request, &options.package, range.as_ref(), emission::EmissionOptions { debug, requirements, record_ir, factory }, kernel)
                },
                |error| error,
            )?;
    work.poll()?;
    Ok(result)
}

fn admit(
    request: &TypeEmissionRequest,
    options: &TargetRenderOptionsV1,
    range: bool,
    factory: bool,
) -> Result<(), RenderRejected> {
    let (issue, message) = if request.dialect
        != (Dialect::Kotlin {
            route: KotlinRoute::Jvm,
            jvm_target: Some(17),
        }) {
        (
            ValidationIssue::Kind,
            "Select Kotlin/JVM with JVM target 17",
        )
    } else if !request.codecs.is_empty() {
        return Err(reject(
            ValidationIssue::Codec,
            RenderRejectCode::UnsupportedCodec,
            if range {
                "Kotlin Range codec emission requires a typed bundle bound to the approved wire factory and complete graph codec signatures"
            } else {
                "Kotlin codec bindings are unavailable"
            },
            None,
        ));
    } else if !request.native_exports.is_empty() {
        (
            ValidationIssue::Export,
            "Kotlin native exports require the JNI binding lane",
        )
    } else if !request.graph.aliases.is_empty() {
        (
            ValidationIssue::Kind,
            "Kotlin source alias declarations are unavailable",
        )
    } else if !request.origins.mappings.is_empty() {
        (
            ValidationIssue::Origin,
            "Kotlin rendering requires origin entries without pre-existing artifact mappings",
        )
    } else if !options.opaque.is_empty()
        || !options.layouts.is_empty()
        || (!factory && !options.bindings.is_empty())
    {
        (
            ValidationIssue::Helper,
            "Kotlin external bindings, opaque layouts and frames are unavailable",
        )
    } else {
        return Ok(());
    };
    Err(reject(
        issue,
        RenderRejectCode::ContractMismatch,
        message,
        None,
    ))
}
