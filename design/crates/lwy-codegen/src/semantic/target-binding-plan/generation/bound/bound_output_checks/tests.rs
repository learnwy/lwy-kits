use super::*;

#[test]
fn final_publication_rejects_a_fresh_ledger_over_identical_request_and_control() {
    let request = request();
    let probe = Probe(Cell::new(RenderControlStateV1::Continue));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut original = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let candidate = finalized(&request, &mut original);
    let mut fresh = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    assert!(matches!(
        publish_target_bound_types_with_work_v1(candidate, &mut fresh),
        Err(SourceTypeRenderErrorV1::Rejected(_))
    ));
    let candidate = finalized(&request, &mut original);
    assert!(publish_target_bound_types_with_work_v1(candidate, &mut original).is_ok());
}

#[test]
fn source_bound_read_retains_the_first_terminal_without_retaining_the_probe() {
    let request = request();
    let probe = Probe(Cell::new(RenderControlStateV1::Continue));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let output =
        publish_target_bound_types_with_work_v1(finalized(&request, &mut owner), &mut owner)
            .unwrap()
            .into_source();
    probe.0.set(RenderControlStateV1::Cancelled);
    assert!(matches!(
        output.read(&control),
        Err(SourceTypeRenderErrorV1::Cancelled)
    ));
    probe.0.set(RenderControlStateV1::Invalidated);
    assert!(matches!(
        output.read(&control),
        Err(SourceTypeRenderErrorV1::Cancelled)
    ));
}

#[test]
fn sibling_source_control_guard_checks_exact_objects_and_preserves_the_first_stop() {
    let request = request();
    let probe = Probe(Cell::new(RenderControlStateV1::Continue));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let copied_control = control;
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    owner.unit().unwrap();
    owner.check(&request, Some(&control)).unwrap();
    assert!(matches!(
        owner.check(&request, Some(&copied_control)),
        Err(SourceTypeRenderErrorV1::Rejected(_))
    ));
    owner.check(&request, Some(&control)).unwrap();
    let copied_request = request.clone();
    assert!(matches!(
        owner.check(&copied_request, Some(&control)),
        Err(SourceTypeRenderErrorV1::Rejected(_))
    ));
    probe.0.set(RenderControlStateV1::Cancelled);
    assert!(matches!(
        owner.check(&request, Some(&copied_control)),
        Err(SourceTypeRenderErrorV1::Cancelled)
    ));
    probe.0.set(RenderControlStateV1::Invalidated);
    assert!(matches!(
        owner.check(&request, Some(&control)),
        Err(SourceTypeRenderErrorV1::Cancelled)
    ));
}

#[test]
fn stop_before_publication_returns_no_output_and_disposal_allocates_nothing() {
    let request = request();
    let probe = Probe(Cell::new(RenderControlStateV1::Continue));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let candidate = finalized(&request, &mut owner);
    probe.0.set(RenderControlStateV1::Invalidated);
    crate::semantic::cleanup_observer::reset();
    let observation = crate::semantic::cleanup_observer::begin();
    let result = publish_target_bound_types_with_work_v1(candidate, &mut owner);
    drop(observation);
    assert!(matches!(result, Err(SourceTypeRenderErrorV1::Invalidated)));
    assert_eq!(
        crate::semantic::cleanup_observer::allocation_counts(),
        (0, 0)
    );
}

#[test]
fn actual_aggregate_copier_reserves_wide_and_deep_reference_cleanup_before_a_stop() {
    let mut request = request();
    request.limits.steps = u64::MAX;
    let probe = Probe(Cell::new(RenderControlStateV1::Continue));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let mut base = finalized(&request, &mut owner);
    let mut types = base.output.types.take().unwrap();
    let mut reference = TargetTypeRefV1::Library {
        declaration: symbol("wide"),
        arguments: (0..4096)
            .map(|_| TargetTypeRefV1::Graph(TypeId(1)))
            .collect(),
    };
    for _ in 0..256 {
        reference = TargetTypeRefV1::Library {
            declaration: symbol("deep"),
            arguments: vec![reference],
        };
    }
    types.api.operations.push(TypeOperationV1 {
        type_id: TypeId(1),
        role: ValueOperationRoleV1::Clone,
        member: None,
        target: EmittedSymbol {
            module: vec![],
            name: "synthetic".into(),
            artifact: "synthetic.rs".into(),
        },
        signature: ConcreteTargetSignatureV1 {
            context: TargetContextV1::Call,
            parameters: vec![],
            returns: reference,
            return_ownership: ReturnOwnership::Value,
            convention: TargetConventionV1::Leaf,
        },
        visibility: TargetVisibilityV1::Public,
        ownership: vec![],
        return_ownership: ReturnOwnership::Value,
    });
    let binding = base.output.binding.clone();
    let plan = TargetBindingPlanV1 {
        schema: "lwy.target-binding-plan".into(),
        major: 1,
        minor: 0,
        contract: request.graph.semantics.clone(),
        binding: binding.clone(),
        library: symbol("owner").module.package,
        bundle_content: digest(),
        index: vec![],
        instances: vec![],
    };
    let copied = owner
        .with_wire(
            &request,
            |k| {
                let plan = ResolvedTargetBindingPlanV1 {
                    owned: Owned::copy(&plan, k)?,
                    terminal: Cell::new(None),
                };
                super::super::bound_final::copy_output(&types, &binding, plan, k)
            },
            super::super::super::super::error::rejected,
        )
        .unwrap();
    let identity = owner.bind_identity().unwrap();
    let finalized = FinalizedTargetBoundTypesV1 {
        output: copied,
        identity,
    };
    probe.0.set(RenderControlStateV1::Cancelled);
    crate::semantic::cleanup_observer::reset();
    let observation = crate::semantic::cleanup_observer::begin();
    let result = publish_target_bound_types_with_work_v1(finalized, &mut owner);
    drop(observation);
    assert!(matches!(result, Err(SourceTypeRenderErrorV1::Cancelled)));
    assert_eq!(
        crate::semantic::cleanup_observer::allocation_counts(),
        (0, 0)
    );
}
