//! Original mapping laws and controlled path admission through both Range owners.
use super::*;
#[test]
fn original_mapping_laws_hold_before_structural_range_owner_publication() {
    let (mut request, _, projection, range, integers) = range_fixture();
    request.origins.mappings.push(original_mapping());
    let validation = RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    let context = RangeValidationContextV1 {
        validation: &validation,
        range_declaration: &range,
        integer_declarations: &integers,
        approved_bindings: &projection.range_bindings,
    };
    assert!(validate_range_request_v1(&request, &context).is_ok());
    let mut failures = Vec::new();
    for case in ORIGINAL_MAPPING_CASES {
        let mut request = request.clone();
        corrupt_original_mapping(&mut request.origins.mappings[0], case);
        let actual = validate_range_request_v1(&request, &context)
            .err()
            .map(|error| error.code);
        if actual != Some(RenderRejectCode::GraphInvalid) {
            failures.push((case, actual));
        }
    }
    assert!(
        failures.is_empty(),
        "original request mapping structural Range: {failures:?}"
    );
}
#[test]
fn original_mapping_laws_hold_before_controlled_range_owner_publication() {
    let (mut request, _, projection, range, integers) = range_fixture();
    request.origins.mappings.push(original_mapping());
    let validation = RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    let context = RangeValidationContextV1 {
        validation: &validation,
        range_declaration: &range,
        integer_declarations: &integers,
        approved_bindings: &projection.range_bindings,
    };
    let probe = Probe {
        calls: Cell::new(0),
        stop_at: u64::MAX,
        state: RenderControlStateV1::Cancelled,
    };
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    assert!(
        validate_range_source_request_v1(&request, &context, &projection.binding, &control).is_ok()
    );
    let mut failures = Vec::new();
    for case in ORIGINAL_MAPPING_CASES {
        let mut request = request.clone();
        corrupt_original_mapping(&mut request.origins.mappings[0], case);
        let actual =
            validate_range_source_request_v1(&request, &context, &projection.binding, &control)
                .err()
                .map(|error| match error {
                    SourceTypeRenderErrorV1::Rejected(error) => error.code,
                    other => panic!("unexpected terminal control: {other:?}"),
                });
        if actual != Some(RenderRejectCode::GraphInvalid) {
            failures.push((case, actual));
        }
    }
    assert!(
        failures.is_empty(),
        "original request mapping controlled Range: {failures:?}"
    );
}

fn mapping_path_validation(
    path: String,
    steps: u64,
    stop_at: u64,
    state: RenderControlStateV1,
) -> (Result<(), SourceTypeRenderErrorV1>, u64) {
    let mut mapping = original_mapping();
    mapping.artifact = path;
    mapping_validation(vec![mapping], steps, stop_at, state)
}
fn mapping_validation(
    mappings: Vec<GeneratedMapping>,
    steps: u64,
    stop_at: u64,
    state: RenderControlStateV1,
) -> (Result<(), SourceTypeRenderErrorV1>, u64) {
    let (mut request, _, projection, range, integers) = range_fixture();
    request.origins.mappings = mappings;
    request.limits.steps = steps;
    let validation = RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    let context = RangeValidationContextV1 {
        validation: &validation,
        range_declaration: &range,
        integer_declarations: &integers,
        approved_bindings: &projection.range_bindings,
    };
    let probe = Probe {
        calls: Cell::new(0),
        stop_at,
        state,
    };
    let result = validate_range_source_request_v1(
        &request,
        &context,
        &projection.binding,
        &SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 1,
        },
    )
    .map(|_| ());
    (result, probe.calls.get())
}
#[test]
fn original_mapping_path_work_obeys_limits_and_latches_first_terminal_before_owner() {
    let invalid = |prefix: usize| format!("{}/../invalid.ts", "x".repeat(prefix));
    let (short, short_polls) = mapping_path_validation(
        invalid(1),
        u64::MAX,
        u64::MAX,
        RenderControlStateV1::Continue,
    );
    let (long, long_polls) = mapping_path_validation(
        invalid(4096),
        u64::MAX,
        u64::MAX,
        RenderControlStateV1::Continue,
    );
    for result in [short, long] {
        assert!(
            matches!(result, Err(SourceTypeRenderErrorV1::Rejected(error)) if error.code == RenderRejectCode::GraphInvalid)
        );
    }
    assert!(
        long_polls >= short_polls + 4095,
        "original mapping path bytes must admit controlled work before rejection"
    );
    let (limited, _) = mapping_path_validation(
        invalid(4096),
        short_polls + 1024,
        u64::MAX,
        RenderControlStateV1::Continue,
    );
    assert!(
        matches!(limited, Err(SourceTypeRenderErrorV1::Rejected(error)) if error.code == RenderRejectCode::Limit)
    );
    let stop_at = short_polls + 512;
    for (state, expected) in [
        (
            RenderControlStateV1::Cancelled,
            SourceTypeRenderErrorV1::Cancelled,
        ),
        (
            RenderControlStateV1::Invalidated,
            SourceTypeRenderErrorV1::Invalidated,
        ),
    ] {
        let (result, polls) =
            mapping_path_validation(invalid(4096), short_polls + 1024, stop_at, state);
        assert_eq!(result, Err(expected));
        assert_eq!(
            polls, stop_at,
            "first terminal state wins before quota/rejection, with no owner or disposal polling"
        );
    }
}

#[test]
fn original_mapping_and_origin_visits_admit_work_before_later_invalid_reference() {
    for origin_visits in [false, true] {
        let mappings = |length| {
            if origin_visits {
                let mut mapping = original_mapping();
                mapping.origins = vec![OriginId(1); length];
                mapping.origins.push(OriginId(999));
                vec![mapping]
            } else {
                let mut mappings = vec![original_mapping(); length];
                let mut invalid = original_mapping();
                invalid.generated = ByteRange { start: 1, end: 0 };
                mappings.push(invalid);
                mappings
            }
        };
        let (short, short_polls) = mapping_validation(
            mappings(1),
            u64::MAX,
            u64::MAX,
            RenderControlStateV1::Continue,
        );
        let (long, long_polls) = mapping_validation(
            mappings(128),
            u64::MAX,
            u64::MAX,
            RenderControlStateV1::Continue,
        );
        for result in [short, long] {
            assert!(
                matches!(result, Err(SourceTypeRenderErrorV1::Rejected(error)) if error.code == RenderRejectCode::GraphInvalid)
            );
        }
        assert!(
            long_polls >= short_polls + 127,
            "every mapping and origin visit must charge before later rejection"
        );
        let (limited, _) = mapping_validation(
            mappings(128),
            short_polls + 64,
            u64::MAX,
            RenderControlStateV1::Continue,
        );
        assert!(
            matches!(limited, Err(SourceTypeRenderErrorV1::Rejected(error)) if error.code == RenderRejectCode::Limit)
        );
        for (state, expected) in [
            (
                RenderControlStateV1::Cancelled,
                SourceTypeRenderErrorV1::Cancelled,
            ),
            (
                RenderControlStateV1::Invalidated,
                SourceTypeRenderErrorV1::Invalidated,
            ),
        ] {
            let stop_at = short_polls + 32;
            let (result, polls) =
                mapping_validation(mappings(128), short_polls + 64, stop_at, state);
            assert_eq!(result, Err(expected));
            assert_eq!(polls, stop_at);
        }
    }
}
