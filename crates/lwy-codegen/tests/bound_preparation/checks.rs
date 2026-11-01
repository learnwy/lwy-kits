use super::super::*;
use lwy_codegen::semantic::target_types::*;
struct NoGeneratedBytes;
impl TargetArtifactBytesV1 for NoGeneratedBytes {
    fn get(&self, _: &str) -> Option<&[u8]> {
        panic!("preparation attempted generated artifact access")
    }
}
pub(super) fn facts<'a>(input: &TargetBindingInputsV1<'a>) -> TargetBindingPreInputsV1<'a> {
    TargetBindingPreInputsV1 {
        contract: input.contract,
        binding: input.binding,
        library: input.library,
        bundle_content: input.bundle_content,
        builtins: input.builtins,
        constructors: input.constructors,
        native_events: input.native_events,
        index: input.index,
        catalogue_leaves: input.catalogue_leaves,
        grammar_leaves: input.grammar_leaves,
        resources: input.resources,
        operations: input.operations,
        declarations: input.declarations,
        types: input.types,
        scalars: input.scalars,
        array: input.array,
        result: input.result,
        size_error: input.size_error,
        name_limits: input.name_limits,
        package: input.package,
        helpers: input.helpers,
        finite_helpers: input.finite_helpers,
        occupied: input.occupied,
        dependency_artifacts: &NoGeneratedBytes,
    }
}
#[test]
fn prepare_without_generated_bytes_guards_the_original_ledger_and_rejects_bad_facts() {
    let f = PlanFixture::new(false);
    f.with_inputs(|input| {
        let facts = facts(input);
        let structural = TargetRenderOptionsV1 {
            package: f.package.clone(),
            bindings: vec![f.plan.instances[0].selection.clone()],
            opaque: vec![],
            layouts: vec![],
        };
        let resource_inputs = TargetResourceInputsV1 {
            declarations: f.projection.declarations.clone(),
            support_types: vec![],
        };
        let validation = RenderValidationContext {
            semantics: f.request.graph.semantics.clone(),
            opaque_declarations: vec![],
        };
        let context = TargetBindingPreContextV1 {
            internal_hasher: None,
            request: &f.request,
            structural: &structural,
            binding: &f.projection.binding,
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
        let mut owner = SourceTargetWorkV1::new(&f.request, &control, None).unwrap();
        owner.unit().unwrap();
        let prepared =
            prepare_target_binding_plan_with_work_v1(&f.plan, &context, &mut owner).unwrap();
        assert_eq!(prepared.read_with_work(&mut owner).unwrap().plan, &f.plan);
        let mut fresh = SourceTargetWorkV1::new(&f.request, &control, None).unwrap();
        assert!(prepared.read_with_work(&mut fresh).is_err());
        let artifact = prepared.plan_artifact_with_work_v1(&mut owner).unwrap();
        assert_eq!(artifact.path, "binding.json");
        let mut changed = f.plan.clone();
        changed.instances[0].normalized_signature.parameters.clear();
        assert!(prepare_target_binding_plan_with_work_v1(&changed, &context, &mut owner).is_err());
        let missing = TargetBindingPreInputsV1 {
            operations: &[],
            ..facts
        };
        let missing_context = TargetBindingPreContextV1 {
            internal_hasher: context.internal_hasher,
            facts: &missing,
            ..context
        };
        assert!(
            prepare_target_binding_plan_with_work_v1(&f.plan, &missing_context, &mut owner)
                .is_err()
        );
        let duplicate = [input.builtins[0], input.builtins[0]];
        let bad = TargetBindingPreInputsV1 {
            builtins: &duplicate,
            ..facts
        };
        let bad_context = TargetBindingPreContextV1 {
            internal_hasher: context.internal_hasher,
            facts: &bad,
            ..context
        };
        assert!(
            prepare_target_binding_plan_with_work_v1(&f.plan, &bad_context, &mut owner).is_err()
        );
        let extra = vec!["extra/leaf".to_owned()];
        let bad = TargetBindingPreInputsV1 {
            catalogue_leaves: &extra,
            ..facts
        };
        let bad_context = TargetBindingPreContextV1 {
            internal_hasher: context.internal_hasher,
            facts: &bad,
            ..context
        };
        assert!(
            prepare_target_binding_plan_with_work_v1(&f.plan, &bad_context, &mut owner).is_err()
        );
        probe.0.set(RenderControlStateV1::Invalidated);
        assert!(matches!(
            prepared.read_with_work(&mut owner),
            Err(SourceTypeRenderErrorV1::Invalidated)
        ));
    });
}
#[test]
fn finalization_requires_the_prepared_plan_to_be_indexed_in_the_actual_assembly() {
    let f = PlanFixture::new(false);
    f.with_inputs(|input| {
        let facts = facts(input);
        let structural = TargetRenderOptionsV1 {
            package: f.package.clone(),
            bindings: vec![f.plan.instances[0].selection.clone()],
            opaque: vec![],
            layouts: vec![],
        };
        let resource_inputs = TargetResourceInputsV1 {
            declarations: f.projection.declarations.clone(),
            support_types: vec![],
        };
        let validation = RenderValidationContext {
            semantics: f.request.graph.semantics.clone(),
            opaque_declarations: vec![],
        };
        let context = TargetBindingPreContextV1 {
            internal_hasher: None,
            request: &f.request,
            structural: &structural,
            binding: &f.projection.binding,
            resource_inputs: &resource_inputs,
            validation: &validation,
            facts: &facts,
            artifact_path: "binding.json",
        };
        let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 256,
        };
        let mut owner = SourceTargetWorkV1::new(&f.request, &control, None).unwrap();
        let prepared =
            prepare_target_binding_plan_with_work_v1(&f.plan, &context, &mut owner).unwrap();
        let options = TargetTypeAssemblyOptionsV1 {
            internal_hasher: None,
            structural: &structural,
            binding: &f.projection.binding,
            resource_inputs: &resource_inputs,
        };
        let assembly = prepare_target_types_with_work_v1(
            &f.request,
            &f.types,
            &f.projection,
            &options,
            &validation,
            &mut owner,
        )
        .unwrap();
        assert!(
            finalize_target_bound_types_with_work_v1(
                &prepared,
                &assembly,
                input.declarations_in_artifacts,
                &mut owner
            )
            .is_err()
        );
        let mut types = f.types.clone();
        types
            .rendered
            .files
            .push(prepared.plan_artifact_with_work_v1(&mut owner).unwrap());
        let assembly = prepare_target_types_with_work_v1(
            &f.request,
            &types,
            &f.projection,
            &options,
            &validation,
            &mut owner,
        )
        .unwrap();
        let mut wrong_role = f.plan.instances[0].roles[0].clone();
        wrong_role.signature.parameters.clear();
        let actual = &input.declarations_in_artifacts[0];
        let wrong = [BindingArtifactInputV1 {
            declaration: BindingArtifactDeclarationV1::Role(&wrong_role),
            package: actual.package,
            symbol: actual.symbol,
            declaration_start: actual.declaration_start,
            declaration_end: actual.declaration_end,
            origin: actual.origin,
        }];
        assert!(
            finalize_target_bound_types_with_work_v1(&prepared, &assembly, &wrong, &mut owner)
                .is_err()
        );
        let mut fresh = SourceTargetWorkV1::new(&f.request, &control, None).unwrap();
        let mixed = prepare_target_types_with_work_v1(
            &f.request,
            &types,
            &f.projection,
            &options,
            &validation,
            &mut fresh,
        )
        .unwrap();
        assert!(
            finalize_target_bound_types_with_work_v1(
                &prepared,
                &mixed,
                input.declarations_in_artifacts,
                &mut owner
            )
            .is_err()
        );
        let finalized = finalize_target_bound_types_with_work_v1(
            &prepared,
            &assembly,
            input.declarations_in_artifacts,
            &mut owner,
        )
        .unwrap();
        drop(finalized);
    });
}
