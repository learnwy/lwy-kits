#[path = "target-resource-support/mod.rs"]
mod baseline;
#[path = "semantic-binding-fixtures/mod.rs"]
mod fixture;
#[path = "semantic-binding-fixtures/plan.rs"]
mod plan_fixture;
use fixture::*;
use lwy_codegen::semantic::{
    graph::*, render_control::*, target_binding_plan::*, target_resource::*,
};
use plan_fixture::*;
use std::cell::Cell;
#[test]
fn actual_case_identity_survives_resource_and_complete_binding_admission() {
    let f = PlanFixture::new(true);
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
        let reference = reference(&artifact);
        let reader = read_target_binding_plan_v1(
            &artifact.bytes,
            &TargetBindingAdmissionV1 {
                artifact: &reference,
                limits: &f.request.limits,
                inputs,
            },
        )
        .unwrap();
        let OperationIdentityV1::Declaration(symbol) = &reader.plan().instances[0].key.operation
        else {
            panic!("case declaration was erased")
        };
        assert_eq!(symbol.kind, DeclarationKind::Case);
    });
}
#[test]
fn wrong_category_and_identity_only_cannot_replace_case_callability() {
    let mut f = PlanFixture::new(true);
    f.source_symbol.kind = DeclarationKind::Record;
    f.rebuild();
    assert!(matches!(
        target_type_resource_v1(&f.request, &f.types, &f.projection),
        Err(TargetResourceReadErrorV1::GraphInvalid)
    ));
    let mut f = PlanFixture::new(true);
    f.projection
        .declarations
        .iter_mut()
        .find(|d| d.symbol == f.source_symbol)
        .unwrap()
        .body = DeclarationBodyV1::IdentityOnly;
    // This metadata can retain provenance but cannot establish the binding signature.
    f.with_inputs(|inputs| {
        let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 256,
        };
        let mut work = SourceTargetWorkV1::new(&f.request, &control, None).unwrap();
        assert!(
            validate_target_binding_plan_with_work_v1(
                &f.request,
                &f.plan,
                inputs,
                "binding.json",
                &mut work
            )
            .is_err()
        );
    });
}
