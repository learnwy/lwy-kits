//! Round01 Range regressions use structural DTOs; all sources remain UNRUN.
#[path = "target-resource-support/mod.rs"]
mod support;
use lwy_codegen::semantic::{
    graph::*, range_protocol::*, render_control::*, request::*, target_resource::*, validate::*,
};
use std::cell::Cell;
use support::*;
struct Probe {
    calls: Cell<u64>,
    stop_at: u64,
    state: RenderControlStateV1,
}
impl RenderControlProbeV1 for Probe {
    fn poll(&self) -> RenderControlStateV1 {
        let calls = self.calls.get() + 1;
        self.calls.set(calls);
        if calls >= self.stop_at {
            self.state
        } else {
            RenderControlStateV1::Continue
        }
    }
}

#[test]
fn both_range_owners_reject_bad_roots_aliases_and_request_limits() {
    for case in 0..12 {
        let (mut request, _, projection, range, integers) = range_fixture();
        let expected = if case < 6 {
            RenderRejectCode::GraphInvalid
        } else {
            RenderRejectCode::Limit
        };
        match case {
            0 => request.graph.roots = vec![TypeId(999)],
            1 => request.graph.roots.push(TypeId(17)),
            2 => request.graph.aliases.push(TypeAlias {
                symbol: symbol("Alias", DeclarationKind::Alias),
                target: TypeId(999),
                visibility: Visibility::Private,
                origin: OriginId(1),
            }),
            3 => request.graph.aliases.push(TypeAlias {
                symbol: symbol("Alias", DeclarationKind::Record),
                target: TypeId(17),
                visibility: Visibility::Private,
                origin: OriginId(1),
            }),
            4 => request.graph.aliases.push(TypeAlias {
                symbol: symbol("Alias", DeclarationKind::Alias),
                target: TypeId(17),
                visibility: Visibility::Private,
                origin: OriginId(999),
            }),
            5 => {
                let alias = TypeAlias {
                    symbol: symbol("Alias", DeclarationKind::Alias),
                    target: TypeId(17),
                    visibility: Visibility::Private,
                    origin: OriginId(1),
                };
                request.graph.aliases = vec![alias.clone(), alias];
            }
            6 => request.limits.type_nodes = 4,
            7 => request.limits.type_nodes = 0,
            8 => request.limits.artifact_files = 0,
            9 => request.limits.artifact_bytes = 0,
            10 => request.limits.steps = 0,
            _ => request.limits.steps = 1,
        }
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
        assert!(
            matches!(validate_range_request_v1(&request,&context),Err(error)if error.code==expected),
            "structural case {case}"
        );
        let probe = Probe {
            calls: Cell::new(0),
            stop_at: u64::MAX,
            state: RenderControlStateV1::Cancelled,
        };
        assert!(
            matches!(validate_range_source_request_v1(&request,&context,&projection.binding,&SourceRenderControlV1{probe:&probe,max_work_between_polls:1}),Err(SourceTypeRenderErrorV1::Rejected(error))if error.code==expected),
            "controlled case {case}"
        );
    }
    let (mut request, _, projection, range, integers) = range_fixture();
    request.graph.aliases.push(TypeAlias {
        symbol: symbol("Alias", DeclarationKind::Alias),
        target: TypeId(17),
        visibility: Visibility::Private,
        origin: OriginId(1),
    });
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
    let probe = Probe {
        calls: Cell::new(0),
        stop_at: u64::MAX,
        state: RenderControlStateV1::Cancelled,
    };
    assert!(
        validate_range_source_request_v1(
            &request,
            &context,
            &projection.binding,
            &SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: 1
            }
        )
        .is_ok()
    );
}

fn long_integer_validation(
    length: usize,
    stop_at: u64,
    state: RenderControlStateV1,
) -> (Result<(), SourceTypeRenderErrorV1>, u64) {
    let (request, _, mut projection, range, mut integers) = range_fixture();
    let selected = integers
        .iter_mut()
        .find(|integer| integer.kind == ScalarKind::UInt8)
        .unwrap();
    selected.declaration.module.package.name = "x".repeat(length);
    let DeclType::Named { args, .. } =
        &mut projection.range_bindings[0].to_wire_signature.parameters[0].ty
    else {
        panic!("Range parameter");
    };
    let DeclArgument::Type(DeclType::Named { symbol, .. }) = &mut args[0] else {
        panic!("integer parameter");
    };
    *symbol = selected.declaration.clone();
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
fn nested_range_integer_identity_is_metered_and_can_stop_in_the_added_comparison() {
    let (short, short_polls) =
        long_integer_validation(1, u64::MAX, RenderControlStateV1::Cancelled);
    assert!(short.is_ok());
    let (long, long_polls) =
        long_integer_validation(4096, u64::MAX, RenderControlStateV1::Cancelled);
    assert!(long.is_ok());
    assert!(
        long_polls >= short_polls + 4095,
        "equal long names require per-byte work admission"
    );
    let stop_at = short_polls + 2048;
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
        let (result, polls) = long_integer_validation(4096, stop_at, state);
        assert_eq!(result, Err(expected));
        assert_eq!(
            polls, stop_at,
            "first terminal result remains latched through disposal"
        );
    }
}

#[test]
fn standalone_companion_rejects_both_legacy_profiles_but_keeps_portable() {
    let (request, types, projection) = portable_range_fixture();
    assert!(range_module_api_v1(&types.rendered).is_ok());
    for profile in [CodecProfile::LegacyDeclV1, CodecProfile::CheckedLegacyV1] {
        let mut rendered = types.rendered.clone();
        let mut api = range_module_api_v1(&rendered).unwrap();
        for operation in &mut api.ranges[0].operations {
            if let Some(identity) = &mut operation.codec_identity {
                identity.profile = profile;
            }
        }
        let path = projection.range_companion.as_ref().unwrap();
        *rendered
            .files
            .iter_mut()
            .find(|file| &file.path == path)
            .unwrap() = range_module_artifact_v1(&api, path, &request.limits).unwrap();
        assert!(matches!(
            range_module_api_v1(&rendered),
            Err(TargetResourceReadErrorV1::RangeMismatch)
        ));
    }
}

#[path = "target-resource-support/original-mapping-range.rs"]
mod original_mapping_range;
