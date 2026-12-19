//! Range uses an authenticated attachment; an empty operation set isolates transport.
use super::checks::facts;
use super::*;
use lwy_codegen::semantic::range_protocol::*;
#[test]
fn structural_and_source_range_preparation_keep_the_original_attachment_and_spent_work() {
    let f = PlanFixture::new(false);
    let (request, _, projection, declaration, integers) = crate::baseline::range_fixture();
    let validation = RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    let range_context = RangeValidationContextV1 {
        validation: &validation,
        range_declaration: &declaration,
        integer_declarations: &integers,
        approved_bindings: &projection.range_bindings,
    };
    let range = validate_range_request_v1(&request, &range_context).unwrap();
    let structural = crate::baseline::composition_options(&request, &projection);
    let resource_inputs = TargetResourceInputsV1 {
        declarations: projection.declarations.clone(),
        support_types: vec![],
    };
    f.with_inputs(|input| {
        let facts = TargetBindingPreInputsV1 {
            binding: &projection.binding,
            helpers: &request.helper_contracts,
            package: &structural.package,
            builtins: &[],
            index: &[],
            catalogue_leaves: &[],
            grammar_leaves: &[],
            operations: &[],
            declarations: &[],
            types: &[],
            scalars: &[],
            constructors: &[],
            finite_helpers: &[],
            native_events: &[],
            ..facts(input)
        };
        let plan = TargetBindingPlanV1 {
            schema: "lwy.target-binding-plan".into(),
            major: 1,
            minor: 0,
            contract: facts.contract.clone(),
            binding: projection.binding.clone(),
            library: facts.library.clone(),
            bundle_content: facts.bundle_content.clone(),
            index: vec![],
            instances: vec![],
        };
        let context = TargetBindingPreContextV1 {
            internal_hasher: None,
            request: &request,
            structural: &structural,
            binding: &projection.binding,
            resource_inputs: &resource_inputs,
            validation: &validation,
            facts: &facts,
            artifact_path: "binding.json",
        };
        let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 1,
        };
        let mut unattached = SourceTargetWorkV1::new(&request, &control, None).unwrap();
        assert!(
            prepare_target_binding_plan_with_work_v1(&plan, &context, &mut unattached).is_err()
        );
        let mut structural_owner =
            SourceTargetWorkV1::from_structural_range(&range, &control).unwrap();
        let imported = structural_owner.performed();
        let prepared =
            prepare_target_binding_plan_with_work_v1(&plan, &context, &mut structural_owner)
                .unwrap();
        assert!(structural_owner.performed() > imported);
        prepared.read_with_work(&mut structural_owner).unwrap();
        let source_range = validate_range_source_request_v1(
            &request,
            &range_context,
            &projection.binding,
            &control,
        )
        .unwrap();
        let mut source_owner =
            SourceTargetWorkV1::new(&request, &control, Some(&source_range)).unwrap();
        let imported = source_owner.performed();
        let prepared =
            prepare_target_binding_plan_with_work_v1(&plan, &context, &mut source_owner).unwrap();
        assert!(source_owner.performed() > imported);
        prepared.read_with_work(&mut source_owner).unwrap();
    });
}
