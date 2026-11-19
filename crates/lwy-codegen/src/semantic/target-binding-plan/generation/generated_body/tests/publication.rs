use super::*;

#[test]
fn generated_finalization_and_publication_require_the_original_work_identity() {
    let f = Fixture::new();
    let probe = Probe::continuing();
    f.with_ready(&probe, 256, |prepared, assembly, body, owner| {
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 256,
        };
        let mut foreign = SourceTargetWorkV1::new(owner.request(), &control, None).unwrap();
        assert!(
            finalize_generated_target_bound_types_with_work_v1(
                &prepared,
                &assembly,
                &[],
                &body,
                &mut foreign
            )
            .is_err()
        );
        let finalized = finalize_generated_target_bound_types_with_work_v1(
            &prepared,
            &assembly,
            &[],
            &body,
            owner,
        )
        .unwrap();
        drop(prepared);
        drop(assembly);
        assert!(publish_target_bound_types_with_work_v1(finalized, &mut foreign).is_err());
    });
}

#[test]
fn original_work_and_first_middle_final_stops_are_preserved_by_the_complete_join() {
    let f = Fixture::new();
    for interval in [1, 256] {
        let probe = Probe::continuing();
        let (polls, cost) = f.with_ready(&probe, interval, |prepared, assembly, body, owner| {
            owner.unit().unwrap();
            let before = owner.performed();
            probe.calls.set(0);
            let finalized = finalize_generated_target_bound_types_with_work_v1(
                &prepared,
                &assembly,
                &[],
                &body,
                owner,
            )
            .unwrap();
            let result = (probe.calls.get(), owner.performed() - before);
            drop(finalized);
            result
        });
        for at in [1, polls / 2, polls] {
            for state in [
                RenderControlStateV1::Cancelled,
                RenderControlStateV1::Invalidated,
            ] {
                let probe = Probe::continuing();
                f.with_ready(&probe, interval, |prepared, assembly, body, owner| {
                    probe.calls.set(0);
                    probe.state.set(state);
                    probe.at.set(at);
                    let result = finalize_generated_target_bound_types_with_work_v1(
                        &prepared,
                        &assembly,
                        &[],
                        &body,
                        owner,
                    );
                    assert!(matches!(
                        (state, result),
                        (
                            RenderControlStateV1::Cancelled,
                            Err(SourceTypeRenderErrorV1::Cancelled)
                        ) | (
                            RenderControlStateV1::Invalidated,
                            Err(SourceTypeRenderErrorV1::Invalidated)
                        )
                    ));
                });
            }
        }
        let probe = Probe::continuing();
        f.with_ready(&probe, interval, |prepared, assembly, body, owner| {
            owner.unit().unwrap();
            owner.tighten_steps(owner.performed() + cost - 1).unwrap();
            assert!(matches!(
                finalize_generated_target_bound_types_with_work_v1(
                    &prepared,
                    &assembly,
                    &[],
                    &body,
                    owner
                ),
                Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
                    code: RenderRejectCode::Limit,
                    ..
                }))
            ));
        });
    }
}

#[test]
fn stopped_publication_disposes_link_owners_without_allocations_and_source_reads_are_guarded() {
    let f = Fixture::new();
    let probe = Probe::continuing();
    f.with_ready(&probe, 256, |prepared, assembly, body, owner| {
        let finalized = finalize_generated_target_bound_types_with_work_v1(
            &prepared,
            &assembly,
            &[],
            &body,
            owner,
        )
        .unwrap();
        drop(prepared);
        drop(assembly);
        probe.at.set(0);
        probe.state.set(RenderControlStateV1::Cancelled);
        crate::semantic::cleanup_observer::reset();
        let observation = crate::semantic::cleanup_observer::begin();
        let result = publish_target_bound_types_with_work_v1(finalized, owner);
        drop(observation);
        assert!(matches!(result, Err(SourceTypeRenderErrorV1::Cancelled)));
        assert_eq!(
            crate::semantic::cleanup_observer::allocation_counts(),
            (0, 0)
        );
    });
    let probe = Probe::continuing();
    let output = f.with_ready(&probe, 256, |prepared, assembly, body, owner| {
        let finalized = finalize_generated_target_bound_types_with_work_v1(
            &prepared,
            &assembly,
            &[],
            &body,
            owner,
        )
        .unwrap();
        drop(prepared);
        drop(assembly);
        publish_target_bound_types_with_work_v1(finalized, owner)
            .unwrap()
            .into_source()
    });
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    assert_eq!(
        output.read(&control).unwrap().body_links()[0].entries()[0].member_path(),
        ["entries", "makeBool", "compiler"]
    );
    probe.at.set(0);
    probe.state.set(RenderControlStateV1::Cancelled);
    assert!(matches!(
        output.read(&control),
        Err(SourceTypeRenderErrorV1::Cancelled)
    ));
    probe.state.set(RenderControlStateV1::Invalidated);
    assert!(matches!(
        output.read(&control),
        Err(SourceTypeRenderErrorV1::Cancelled)
    ));
}
