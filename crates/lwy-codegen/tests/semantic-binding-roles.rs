#[path = "target-resource-support/mod.rs"]
mod baseline;
#[path = "semantic-binding-fixtures/mod.rs"]
mod fixture;
#[path = "semantic-binding-fixtures/plan.rs"]
mod plan_fixture;
#[path = "semantic-binding-fixtures/frame.rs"]
mod frame_fixture;
use fixture::*;
use frame_fixture::FrameFixture;
use lwy_codegen::semantic::{
    render_control::*, target_binding_plan::*, target_resource::*, target_types::*,
};
use std::cell::Cell;
#[test]
fn callback_runtime_overlap_native_events_and_stored_callables_keep_exact_typed_roles() {
    for (runtime, native, stored) in [
        (false, false, false),
        (true, false, false),
        (true, true, false),
        (false, false, true),
    ] {
        let f = FrameFixture::new(runtime, native, stored);
        f.with_inputs(|inputs| {
            let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
            let control = SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: 256,
            };
            let mut work = SourceTargetWorkV1::new(&f.base.request, &control, None).unwrap();
            let artifact = target_binding_plan_with_work_v1(
                &f.base.request,
                &f.base.plan,
                inputs,
                "binding.json",
                &mut work,
            )
            .unwrap_or_else(|error| {
                panic!("runtime={runtime} native={native} stored={stored}: {error:?}")
            });
            let reference = plan_fixture::reference(&artifact);
            let reader = read_target_binding_plan_v1(
                &artifact.bytes,
                &TargetBindingAdmissionV1 {
                    artifact: &reference,
                    limits: &f.base.request.limits,
                    inputs,
                },
            )
            .unwrap();
            assert_eq!(
                reader.plan().instances[0].convention,
                if runtime {
                    TargetConventionV1::RuntimeIntrinsic
                } else {
                    TargetConventionV1::CallbackFrame
                }
            );
            assert_eq!(
                reader.plan().instances[0].roles.last().unwrap().role,
                BindingRoleKindV1::Ack
            );
        });
    }
}
#[test]
fn wrong_roles_channels_activation_and_control_families_reject_before_publication() {
    let f = FrameFixture::new(true, true, false);
    f.with_inputs(|inputs| {
        let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 1,
        };
        for mutation in 0..6 {
            let mut plan = f.base.plan.clone();
            let i = &mut plan.instances[0];
            match mutation {
                0 => {
                    i.roles.pop();
                }
                1 => i.convention = TargetConventionV1::CallbackFrame,
                2 => {
                    i.roles[0].signature.parameters.pop();
                }
                3 => i.control.as_mut().unwrap().channels[0].index = 10,
                4 => i.control.as_mut().unwrap().types[0].role = ControlTypeRoleV1::CompletionSlot,
                _ => i.roles[1].signature.parameters[1] = BindingParameterV1::CallbackReturn,
            };
            let mut work = SourceTargetWorkV1::new(&f.base.request, &control, None).unwrap();
            assert!(
                validate_target_binding_plan_with_work_v1(
                    &f.base.request,
                    &plan,
                    inputs,
                    "binding.json",
                    &mut work
                )
                .is_err(),
                "mutation {mutation} escaped"
            );
        }
    });
}

#[test]
fn reordered_role_and_control_type_tables_produce_the_same_canonical_artifact() {
    fn encode(f: &FrameFixture) -> lwy_codegen::semantic::symbol::ArtifactFile {
        f.with_inputs(|inputs| {
            let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
            let control = SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: 256,
            };
            let mut work = SourceTargetWorkV1::new(&f.base.request, &control, None).unwrap();
            target_binding_plan_with_work_v1(
                &f.base.request,
                &f.base.plan,
                inputs,
                "binding.json",
                &mut work,
            )
            .unwrap()
        })
    }
    let mut f = FrameFixture::new(true, true, false);
    let expected = encode(&f);
    f.base.plan.instances[0].roles.reverse();
    f.base.plan.instances[0]
        .control
        .as_mut()
        .unwrap()
        .types
        .reverse();
    let actual = encode(&f);
    assert_eq!(actual.bytes, expected.bytes);
    assert_eq!(actual.content, expected.content);
}

#[test]
fn generated_namespace_collision_reports_both_provenances() {
    let mut f = FrameFixture::new(false, false, false);
    // The independent synthetic producer claims an emitted control declaration
    // whose transformed name conflicts with the resource's existing Value type.
    let ty = f.base.plan.instances[0]
        .control
        .as_mut()
        .unwrap()
        .types
        .iter_mut()
        .find(|t| t.role == ControlTypeRoleV1::CallbackRequest)
        .unwrap();
    let old = ty.target.name.clone();
    ty.target.name = "value".into();
    ty.target.module = vec!["FIXTURE".into()];
    let span = f.spans.iter_mut().find(|(s, _, _)| s.name == old).unwrap();
    span.0.name = ty.target.name.clone();
    span.0.module = ty.target.module.clone();
    f.with_inputs(|inputs| {
        let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 256,
        };
        let mut work = SourceTargetWorkV1::new(&f.base.request, &control, None).unwrap();
        let error = match target_binding_plan_with_work_v1(
            &f.base.request,
            &f.base.plan,
            inputs,
            "binding.json",
            &mut work,
        ) {
            Err(SourceTypeRenderErrorV1::Rejected(error)) => error,
            other => panic!("expected collision, got {other:?}"),
        };
        assert_eq!(
            error.code,
            lwy_codegen::semantic::validate::RenderRejectCode::NameCollision
        );
        assert_eq!(
            error.diagnostics[0].origin,
            Some(lwy_codegen::semantic::graph::OriginId(1))
        );
        assert_eq!(
            error.diagnostics[0].related,
            vec![lwy_codegen::semantic::graph::OriginId(1)]
        );
    });
}

#[test]
fn bound_preparation_validates_callbacks_runtime_overlap_and_native_dependencies() {
    for (runtime, native, stored) in [
        (false, false, false),
        (true, false, false),
        (true, true, false),
        (false, false, true),
    ] {
        let f = FrameFixture::new(runtime, native, stored);
        f.with_inputs(|inputs| {
            assert_prepared(&f.base.request, &f.base.plan, inputs, &f.base.projection)
        });
    }
}
