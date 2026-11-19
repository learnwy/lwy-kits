use super::*;
#[test]
fn independent_pre_inputs_require_capability_and_match_actual_factory_origin() {
    let f = Fixture::new();
    let probe = Probe::continuing();
    f.with_ready(&probe, 256, |prepared, _assembly, admission, owner| {
        let factories = [GeneratedBodyFactoryRequirementV1 {
            export: admission.definitions[0].factory,
            signature_contract: admission.profile.contract,
            origin: OriginId(1),
        }];
        let pre = GeneratedBodyPreInputsV1 {
            profile: admission.profile,
            factories: &factories,
            definitions: admission.definitions,
            wrappers: admission.wrappers,
            helpers: admission.helpers,
            representations: admission.representations,
            contracts: admission.contracts,
        };
        prepared
            .validate_generated_pre_inputs_with_work_v1(&pre, owner)
            .unwrap();
        prepared
            .match_generated_factories_with_work_v1(&pre, admission.factories, owner)
            .unwrap();
        let mut wrong = admission.factories[0].declaration.clone();
        wrong.origin = OriginId(999);
        let actual = [GeneratedBodyFactoryInputV1 {
            declaration: &wrong,
            ..admission.factories[0]
        }];
        assert!(
            prepared
                .match_generated_factories_with_work_v1(&pre, &actual, owner)
                .is_err()
        );
        let profile = GeneratedBodyProfileV1 {
            factory_link: None,
            ..*pre.profile
        };
        let absent = GeneratedBodyPreInputsV1 {
            profile: &profile,
            ..pre
        };
        assert!(
            prepared
                .validate_generated_pre_inputs_with_work_v1(&absent, owner)
                .is_err()
        );
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 256,
        };
        let mut foreign = SourceTargetWorkV1::new(owner.request(), &control, None).unwrap();
        assert!(
            prepared
                .validate_generated_pre_inputs_with_work_v1(&pre, &mut foreign)
                .is_err()
        );
        probe.at.set(0);
        probe.state.set(RenderControlStateV1::Cancelled);
        assert!(matches!(
            prepared.validate_generated_pre_inputs_with_work_v1(&pre, owner),
            Err(SourceTypeRenderErrorV1::Cancelled)
        ));
    });
}
