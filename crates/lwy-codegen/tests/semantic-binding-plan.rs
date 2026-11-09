#[path = "target-resource-support/mod.rs"]
mod baseline;
#[path = "semantic-binding-fixtures/mod.rs"]
mod fixture;
#[path = "semantic-binding-fixtures/plan.rs"]
mod plan_fixture;
mod support;
use fixture::*;
use lwy_codegen::semantic::{
    render_control::*, target_binding_plan::*, target_resource::*, validate::*,
};
use plan_fixture::*;
use std::cell::Cell;
#[test]
fn complete_plan_round_trips_after_all_producer_and_resource_owners_end() {
    let resolved = {
        let f = PlanFixture::new(false);
        f.with_inputs(|inputs| {
            let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
            let control = SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: 1,
            };
            let mut work = SourceTargetWorkV1::new(&f.request, &control, None).unwrap();
            let artifact = target_binding_plan_with_work_v1(
                &f.request,
                &f.plan,
                inputs,
                "binding.json",
                &mut work,
            )
            .unwrap();
            assert_eq!(artifact.content, digest(&artifact.bytes));
            let reference = reference(&artifact);
            read_target_binding_plan_v1(
                &artifact.bytes,
                &TargetBindingAdmissionV1 {
                    artifact: &reference,
                    limits: &f.request.limits,
                    inputs,
                },
            )
            .unwrap()
        })
    };
    assert_eq!(resolved.plan().instances[0].leaf, "fixture/identity");
    assert_eq!(
        resolved.plan().instances[0].roles[0].target,
        resolved.plan().instances[0].selection.target
    );
}
#[test]
fn independent_expected_instances_roles_signatures_and_leaf_sets_are_enforced() {
    let f = PlanFixture::new(false);
    f.with_inputs(|inputs| {
        let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 256,
        };
        for mutate in [0, 1, 2, 3, 4, 5] {
            let mut candidate = f.plan.clone();
            match mutate {
                0 => candidate.instances.clear(),
                1 => candidate.instances.push(candidate.instances[0].clone()),
                2 => {
                    candidate.index[0].disposition =
                        LeafDispositionKindV1::IdentityOnly(IdentityReasonV1::Type)
                }
                3 => candidate.instances[0].roles[0].signature.parameters.clear(),
                4 => {
                    candidate.instances[0].normalized_signature.return_ownership =
                        lwy_codegen::semantic::graph::ReturnOwnership::Owned
                }
                _ => candidate.instances[0].requirements.clear(),
            };
            let mut work = SourceTargetWorkV1::new(&f.request, &control, None).unwrap();
            assert!(
                validate_target_binding_plan_with_work_v1(
                    &f.request,
                    &candidate,
                    inputs,
                    "binding.json",
                    &mut work
                )
                .is_err(),
                "mutation {mutate} escaped"
            );
        }
    });
}
#[test]
fn fresh_reader_distinguishes_integrity_encoding_and_independent_request_mismatch() {
    let f = PlanFixture::new(false);
    f.with_inputs(|inputs| {
        let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 256,
        };
        let mut work = SourceTargetWorkV1::new(&f.request, &control, None).unwrap();
        let artifact = target_binding_plan_with_work_v1(
            &f.request,
            &f.plan,
            inputs,
            "binding.json",
            &mut work,
        )
        .unwrap();
        let original = reference(&artifact);
        let mut bytes = artifact.bytes.clone();
        bytes.push(b' ');
        assert!(matches!(
            read_target_binding_plan_v1(
                &bytes,
                &TargetBindingAdmissionV1 {
                    artifact: &original,
                    limits: &f.request.limits,
                    inputs
                }
            ),
            Err(TargetBindingReadErrorV1::Resource(
                TargetResourceReadErrorV1::Integrity
            ))
        ));
        let mut matching = original.clone();
        matching.bytes = bytes.len() as u64;
        matching.content = digest(&bytes);
        assert!(matches!(
            read_target_binding_plan_v1(
                &bytes,
                &TargetBindingAdmissionV1 {
                    artifact: &matching,
                    limits: &f.request.limits,
                    inputs
                }
            ),
            Err(TargetBindingReadErrorV1::Resource(
                TargetResourceReadErrorV1::Encoding
            ))
        ));
        let mut plan = f.plan.clone();
        plan.binding.request.generation += 1;
        let bytes = encode_target_binding_plan_with_work_v1(&f.request, &plan, &mut work).unwrap();
        matching.bytes = bytes.len() as u64;
        matching.content = digest(&bytes);
        assert!(matches!(
            read_target_binding_plan_v1(
                &bytes,
                &TargetBindingAdmissionV1 {
                    artifact: &matching,
                    limits: &f.request.limits,
                    inputs
                }
            ),
            Err(TargetBindingReadErrorV1::Resource(
                TargetResourceReadErrorV1::RequestMismatch
            ))
        ));
    });
}
#[test]
fn composed_resource_join_keeps_prior_debits_and_latched_control() {
    let f = PlanFixture::new(false);
    f.with_inputs(|inputs| {
        let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 1,
        };
        let cost = {
            let mut work = SourceTargetWorkV1::new(&f.request, &control, None).unwrap();
            validate_target_binding_plan_with_work_v1(
                &f.request,
                &f.plan,
                inputs,
                "binding.json",
                &mut work,
            )
            .unwrap();
            work.performed()
        };
        let mut work = SourceTargetWorkV1::new(&f.request, &control, None).unwrap();
        work.tighten_steps(cost + 30).unwrap();
        for _ in 0..31 {
            work.unit().unwrap();
        }
        assert!(matches!(
            validate_target_binding_plan_with_work_v1(
                &f.request,
                &f.plan,
                inputs,
                "binding.json",
                &mut work
            ),
            Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
                code: RenderRejectCode::Limit,
                ..
            }))
        ));
        probe.0.set(RenderControlStateV1::Invalidated);
        assert!(matches!(
            validate_target_binding_plan_with_work_v1(
                &f.request,
                &f.plan,
                inputs,
                "binding.json",
                &mut work
            ),
            Err(SourceTypeRenderErrorV1::Invalidated)
        ));
        probe.0.set(RenderControlStateV1::Cancelled);
        assert!(matches!(
            validate_target_binding_plan_with_work_v1(
                &f.request,
                &f.plan,
                inputs,
                "binding.json",
                &mut work
            ),
            Err(SourceTypeRenderErrorV1::Invalidated)
        ));
    });
}

mod bound_preparation {
    mod declaration_association;
    mod callable_kinds;
    mod checks;
    mod range_checks;
    mod stop_checks;
}
