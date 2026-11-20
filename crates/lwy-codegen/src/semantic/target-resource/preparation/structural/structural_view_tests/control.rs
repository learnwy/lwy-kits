use super::*;

#[test]
fn restricted_graph_and_wire_operations_retain_the_original_meter_and_terminal() {
    let (request, options, validation) = ordinary();
    let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let mut checked = prepare_structural_target_type_view_with_work_v1(
        &request,
        &options,
        &validation,
        &mut owner,
    )
    .unwrap();
    let graph_spent = checked
        .with_checked_graph(
            |graph, k| {
                let ceiling = k.byte_limit();
                k.limit_bytes(u64::MAX);
                assert_eq!(k.byte_limit(), ceiling);
                k.admit_items(2)?;
                assert!(k.compare_bytes(b"ok", b"ok")?.is_eq());
                let mut buffer = k.buffer(2)?;
                k.append(&mut buffer, b"ok")?;
                assert_eq!(k.finish(buffer)?, b"ok");
                assert!(k.equal(&graph.request().graph.semantics, &validation.semantics)?);
                Ok::<_, E>(k.performed())
            },
            super::super::super::super::assembly::admission::source::mapped,
        )
        .unwrap();
    let error = checked
        .with_work(|scope| {
            scope.with_wire(
                &request,
                |k| {
                    assert!(k.performed() >= graph_spent);
                    k.unit()?;
                    probe.0.set(RenderControlStateV1::Cancelled);
                    assert_eq!(k.poll(), Err(E::Limit));
                    probe.0.set(RenderControlStateV1::Invalidated);
                    k.unit()
                },
                super::super::super::super::assembly::admission::source::mapped,
            )
        })
        .unwrap_err();
    assert_eq!(error, SourceTypeRenderErrorV1::Cancelled);
    drop(checked);
    assert!(owner.performed() > graph_spent);
    assert_eq!(
        owner.poll().unwrap_err(),
        SourceTypeRenderErrorV1::Cancelled
    );
}

#[test]
fn ordinary_identity_pass_charges_even_non_nominal_graph_inspections() {
    let mut request = request();
    request.graph.nodes = (0..64)
        .map(|id| TypeNode {
            id: TypeId(id),
            origin: OriginId(1),
            shape: TypeShape::Scalar(ScalarKind::Bool),
            derives: vec![],
        })
        .collect();
    request.graph.roots = vec![TypeId(0)];
    let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let ceiling = request.graph.nodes.len() as u64 - 1;
    owner.tighten_steps(ceiling).unwrap();
    let result = owner.with_wire(
        &request,
        |k| {
            super::super::super::super::graph::definitions::identities(
                &request.graph.nodes,
                super::super::super::super::graph::definitions::IdentityDomain::OriginalGraph,
                k,
            )
        },
        super::super::super::super::assembly::admission::source::mapped,
    );
    assert_eq!(code(result), RenderRejectCode::Limit);
    assert_eq!(owner.performed(), ceiling);
}

#[test]
fn original_request_identity_and_pending_terminal_precede_preparation() {
    let (request, options, validation) = ordinary();
    let replacement = request.clone();
    let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let mismatch = prepare_structural_target_type_view_with_work_v1(
        &replacement,
        &options,
        &validation,
        &mut owner,
    )
    .err()
    .unwrap();
    assert_eq!(code(Err(mismatch)), RenderRejectCode::ContractMismatch);
    probe.0.set(RenderControlStateV1::Invalidated);
    let stopped = prepare_structural_target_type_view_with_work_v1(
        &replacement,
        &options,
        &validation,
        &mut owner,
    )
    .err()
    .unwrap();
    assert_eq!(stopped, SourceTypeRenderErrorV1::Invalidated);
    probe.0.set(RenderControlStateV1::Cancelled);
    assert_eq!(
        owner.poll().unwrap_err(),
        SourceTypeRenderErrorV1::Invalidated
    );
}

#[test]
fn ordinary_lease_retains_spent_work_and_cannot_raise_a_lowered_ceiling() {
    let (request, options, validation) = ordinary();
    let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let mut checked = prepare_structural_target_type_view_with_work_v1(
        &request,
        &options,
        &validation,
        &mut owner,
    )
    .unwrap();
    let ceiling = checked
        .with_work(|owner| {
            let ceiling = owner.performed() + 64;
            owner.tighten_steps(ceiling)?;
            Ok(ceiling)
        })
        .unwrap();
    let visits = Cell::new(0);
    let result = checked.with_checked_graph(
        |_, k| {
            assert!(k.work.performed() > 0);
            for _ in 0..65 {
                k.unit()?;
                visits.set(visits.get() + 1);
            }
            Ok::<_, E>(())
        },
        super::super::super::super::assembly::admission::source::mapped,
    );
    assert_eq!(code(result), RenderRejectCode::Limit);
    assert_eq!(visits.get(), 64);
    assert_eq!(
        code(checked.with_work(|scope| {
            scope.tighten_steps(request.limits.steps)?;
            assert_eq!(scope.performed(), ceiling);
            scope.unit()
        })),
        RenderRejectCode::Limit
    );
    drop(checked);
    assert_eq!(owner.performed(), ceiling);
    owner.tighten_steps(request.limits.steps).unwrap();
    assert_eq!(code(owner.unit()), RenderRejectCode::Limit);
    assert_eq!(owner.performed(), ceiling);
}

#[test]
fn original_final_poll_and_first_terminal_survive_both_callback_results() {
    let (request, options, validation) = ordinary();
    for interval in [1, 256] {
        for stop in [
            RenderControlStateV1::Cancelled,
            RenderControlStateV1::Invalidated,
        ] {
            for reject in [false, true] {
                let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
                let control = SourceRenderControlV1 {
                    probe: &probe,
                    max_work_between_polls: interval,
                };
                let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
                let mut checked = prepare_structural_target_type_view_with_work_v1(
                    &request,
                    &options,
                    &validation,
                    &mut owner,
                )
                .unwrap();
                let error = checked
                    .with_checked_graph(
                        |graph, k| {
                            assert!(
                                k.equal(&graph.request().graph.semantics, &validation.semantics)?
                            );
                            probe.0.set(stop);
                            if reject { Err(E::GraphInvalid) } else { Ok(()) }
                        },
                        super::super::super::super::assembly::admission::source::mapped,
                    )
                    .unwrap_err();
                let expected = if stop == RenderControlStateV1::Cancelled {
                    SourceTypeRenderErrorV1::Cancelled
                } else {
                    SourceTypeRenderErrorV1::Invalidated
                };
                assert_eq!(error, expected);
                probe.0.set(RenderControlStateV1::Continue);
                let observed = Cell::new(false);
                assert_eq!(
                    checked
                        .with_work(|_| {
                            observed.set(true);
                            Ok(())
                        })
                        .unwrap_err(),
                    expected
                );
                assert!(!observed.get());
                let polls = probe.1.get();
                crate::semantic::cleanup_observer::reset();
                let allocation = crate::semantic::cleanup_observer::begin();
                drop(checked);
                drop(allocation);
                assert_eq!(
                    crate::semantic::cleanup_observer::allocation_counts(),
                    (0, 0)
                );
                assert_eq!(probe.1.get(), polls);
                assert_eq!(owner.poll().unwrap_err(), expected);
            }
        }
    }
}
