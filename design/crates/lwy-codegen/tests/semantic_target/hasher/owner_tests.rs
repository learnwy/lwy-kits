use super::*;
#[test]
fn original_work_readback_and_latched_cancellation_never_reset_spent_work() {
    let mut fixture = HashFixture::new();
    // Original graph order is not dense/canonical order; the original owner remains unchanged.
    fixture.request.graph.nodes.push(TypeNode {
        id: TypeId(1),
        origin: OriginId(1),
        shape: TypeShape::Scalar(ScalarKind::Unit),
        derives: vec![],
    });
    let resource = fixture.assemble(&fixture.approved).unwrap();
    fixture.with_input(&fixture.approved, |input, _, _| {
        let admission = admission(
            &resource,
            fixture.projection.binding.clone(),
            fixture.request.limits.clone(),
        );
        let external = TargetResourceAdmissionWithInternalHasherV1 {
            base: &admission,
            internal_hasher: input,
        };
        let probe = CompositionProbe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 1,
        };
        let mut owner = SourceTargetWorkV1::new(&fixture.request, &control, None).unwrap();
        owner.unit().unwrap();
        let before = owner.performed();
        let read = read_target_type_resource_with_internal_hasher_with_work_v1(
            &resource.bytes,
            &external,
            &Bundle(fixture.types.rendered.files.clone()),
            &mut owner,
        )
        .unwrap();
        assert_eq!(read.binding(), &fixture.projection.binding);
        assert!(owner.performed() > before);
        probe.0.set(RenderControlStateV1::Cancelled);
        assert!(matches!(
            read_target_type_resource_with_internal_hasher_with_work_v1(
                &resource.bytes,
                &external,
                &Bundle(fixture.types.rendered.files.clone()),
                &mut owner
            ),
            Err(SourceTypeRenderErrorV1::Cancelled)
        ));
        let spent = owner.performed();
        let polls = probe.1.get();
        probe.0.set(RenderControlStateV1::Continue);
        drop(read);
        assert!(matches!(
            owner.poll(),
            Err(SourceTypeRenderErrorV1::Cancelled)
        ));
        assert_eq!(owner.performed(), spent);
        assert_eq!(probe.1.get(), polls);
    });
}

#[test]
fn exhausted_original_work_drops_provisional_metadata_without_new_polling() {
    let fixture = HashFixture::new();
    fixture.with_input(&fixture.approved, |_, options, validation| {
        for remaining in [1, 100, 10_000, 50_000] {
            let probe = CompositionProbe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
            let control = SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: 1,
            };
            let mut owner = SourceTargetWorkV1::new(&fixture.request, &control, None).unwrap();
            owner.unit().unwrap();
            let before = owner.performed();
            owner.tighten_steps(before + remaining).unwrap();
            let result = target_definition_closure_from_assembly_with_work_v1(
                &fixture.request,
                &fixture.types.api,
                options,
                validation,
                &mut owner,
            );
            assert!(matches!(
                result,
                Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
                    code: RenderRejectCode::Limit,
                    ..
                }))
            ));
            let spent = owner.performed();
            assert!(spent >= before);
            let polls = probe.1.get();
            drop(result);
            assert_eq!(owner.performed(), spent);
            assert_eq!(probe.1.get(), polls);
        }
    });
}
