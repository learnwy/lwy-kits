use crate::semantic::render::cpp::{
    pipeline::{emission_ir::CppTargetEmissionV1, planning},
    writing::{emission, graph_emission},
};
use crate::semantic::{
    graph::*, render_control::*, request::*, target_resource::*, target_types::*, validate::*,
};

struct Continue;

impl RenderControlProbeV1 for Continue {
    fn poll(&self) -> RenderControlStateV1 {
        RenderControlStateV1::Continue
    }
}

/// Emit concrete ordinary graph values through the selected public C++20 package.
pub fn render_cpp_v1(
    request: &TypeEmissionRequest,
    options: &TargetRenderOptionsV1,
    validation: &RenderValidationContext,
) -> Result<TargetTypesV1, RenderRejected> {
    let control = SourceRenderControlV1 {
        probe: &Continue,
        max_work_between_polls: 256,
    };
    render_cpp_with_control_v1(request, options, validation, &control).map_err(
        |error| match error {
            SourceTypeRenderErrorV1::Rejected(error) => error,
            _ => reject(
                ValidationIssue::Steps,
                RenderRejectCode::Limit,
                "C++ render stopped",
                None,
            ),
        },
    )
}

/// Emit the same ordinary library with the caller's bounded render control and stop reason.
pub fn render_cpp_with_control_v1(
    request: &TypeEmissionRequest,
    options: &TargetRenderOptionsV1,
    validation: &RenderValidationContext,
    control: &SourceRenderControlV1<'_>,
) -> Result<TargetTypesV1, SourceTypeRenderErrorV1> {
    let mut work = SourceTargetWorkV1::new(request, control, None)?;
    let result =
        prepare_structural_target_type_view_with_work_v1(request, options, validation, &mut work)?
            .with_checked_graph(
                |graph, kernel| {
                    let request = graph.request();
                    if !matches!(request.graph.nodes.as_slice(), [node] if node.shape==TypeShape::Scalar(ScalarKind::Bool)) {
                        return graph_emission::emit(request,options,kernel).map(|output|output.0).map_err(wire_error);
                    }
                    let node = admit(request, options)?;
                    emission::emit(request, node, &options.package, kernel).map_err(|error| {
                        if error == TargetResourceReadErrorV1::Limit {
                            reject(
                                ValidationIssue::Steps,
                                RenderRejectCode::Limit,
                                "C++ emission budget exhausted",
                                None,
                            )
                        } else {
                            reject(
                                ValidationIssue::Symbol,
                                RenderRejectCode::ContractMismatch,
                                "C++ package, symbol or artifact mismatch",
                                Some(node.origin),
                            )
                        }
                    })
                },
                |error| error,
            )?;
    work.poll()?;
    Ok(result)
}

/// Emit C++ graph values and keep their actual declaration/body ABI on the original Work.
/// Assembly and Source/runtime authorization remain with their existing owners.
pub fn render_cpp_emission_with_work_v1<'a>(
    request: &'a TypeEmissionRequest,
    options: &TargetRenderOptionsV1,
    validation: &RenderValidationContext,
    work: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<CppTargetEmissionV1<'a>, SourceTypeRenderErrorV1> {
    planning::prepare_cpp_library_with_work_v1(request, options, validation, work)?
        .emit_with_work_v1(work)
}

pub(in crate::semantic::render::cpp) fn wire_error(
    error: TargetResourceReadErrorV1,
) -> RenderRejected {
    reject(
        if error == TargetResourceReadErrorV1::Limit {
            ValidationIssue::Steps
        } else {
            ValidationIssue::Symbol
        },
        if error == TargetResourceReadErrorV1::Limit {
            RenderRejectCode::Limit
        } else {
            RenderRejectCode::ContractMismatch
        },
        "C++ graph output requires its exact public type, operation, package and runtime owners",
        None,
    )
}

fn admit<'a>(
    request: &'a TypeEmissionRequest,
    options: &TargetRenderOptionsV1,
) -> Result<&'a TypeNode, RenderRejected> {
    if !request.codecs.is_empty() {
        return Err(reject(
            ValidationIssue::Codec,
            RenderRejectCode::UnsupportedCodec,
            "The ordinary C++ Bool slice has no codec bindings",
            None,
        ));
    }
    let [node] = request.graph.nodes.as_slice() else {
        return Err(reject(
            ValidationIssue::Kind,
            RenderRejectCode::ContractMismatch,
            "Select a single ordinary Bool owner graph",
            None,
        ));
    };
    if request.dialect != Dialect::Cpp
        || node.shape != TypeShape::Scalar(ScalarKind::Bool)
        || !node.derives.is_empty()
        || !request.graph.aliases.is_empty()
        || !request.native_exports.is_empty()
        || !request.helper_contracts.is_empty()
        || !request.origins.mappings.is_empty()
        || !options.opaque.is_empty()
        || !options.layouts.is_empty()
        || !options.bindings.is_empty()
    {
        return Err(reject(
            ValidationIssue::Kind,
            RenderRejectCode::ContractMismatch,
            "The ordinary C++ Bool slice has no additional shape, derivation, helper, native export or frame bindings",
            Some(node.origin),
        ));
    }
    Ok(node)
}

fn reject(
    issue: ValidationIssue,
    code: RenderRejectCode,
    message: &str,
    origin: Option<OriginId>,
) -> RenderRejected {
    RenderRejected {
        code,
        issue,
        diagnostics: vec![RenderDiagnostic {
            code: "render.cpp.ordinary".into(),
            severity: Severity::Error,
            message: message.into(),
            origin,
            related: vec![],
        }],
    }
}
