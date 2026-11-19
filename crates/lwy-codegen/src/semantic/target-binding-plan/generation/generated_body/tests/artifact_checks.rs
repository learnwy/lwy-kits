use super::associations::rejects;
use super::*;

#[test]
fn retained_artifact_bounds_origin_factory_purpose_and_fixed_identifiers_are_required() {
    let f = Fixture::new();
    let probe = Probe::continuing();
    f.with_ready(&probe, 256, |prepared, assembly, body, owner| {
        for mutation in 0..5 {
            let mut bad = body.links[0].factory.clone();
            match mutation {
                0 => bad.span.end = u64::MAX,
                1 => bad.origin = OriginId(999),
                2 => bad.kind = GeneratedBodyDeclarationKindV1::Implementation,
                3 => bad.visibility = TargetVisibilityV1::CompilerPrivate,
                _ => bad.span.start = b"type Bool = boolean; // ".len() as u64 + 1,
            };
            let factories = [GeneratedBodyFactoryInputV1 {
                declaration: &bad,
                ..body.factories[0]
            }];
            let emissions = [GeneratedBodyEmissionV1 {
                factory: &bad,
                ..body.emissions[0]
            }];
            let links = [GeneratedBodyLinkInputV1 {
                factory: &bad,
                ..body.links[0]
            }];
            rejects(
                &prepared,
                &assembly,
                &GeneratedBodyAdmissionV1 {
                    factories: &factories,
                    emissions: &emissions,
                    links: &links,
                    ..body
                },
                owner,
            );
        }
        let mut bad = body.links[0].entries[0].implementation.clone();
        bad.span.end = u64::MAX;
        let emissions = [GeneratedBodyEmissionV1 {
            implementation: &bad,
            ..body.emissions[0]
        }];
        let entries = [GeneratedBodyEntryLinkInputV1 {
            implementation: &bad,
            ..body.links[0].entries[0]
        }];
        let links = [GeneratedBodyLinkInputV1 {
            entries: &entries,
            ..body.links[0]
        }];
        rejects(
            &prepared,
            &assembly,
            &GeneratedBodyAdmissionV1 {
                emissions: &emissions,
                links: &links,
                ..body
            },
            owner,
        );
        let invalid = vec![
            "entries".into(),
            "computed['value']".into(),
            "compiler".into(),
        ];
        let definitions = [GeneratedBodyDefinitionV1 {
            member_path: &invalid,
            ..body.definitions[0]
        }];
        let emissions = [GeneratedBodyEmissionV1 {
            member_path: &invalid,
            ..body.emissions[0]
        }];
        let entries = [GeneratedBodyEntryLinkInputV1 {
            member_path: &invalid,
            ..body.links[0].entries[0]
        }];
        let links = [GeneratedBodyLinkInputV1 {
            entries: &entries,
            ..body.links[0]
        }];
        rejects(
            &prepared,
            &assembly,
            &GeneratedBodyAdmissionV1 {
                definitions: &definitions,
                emissions: &emissions,
                links: &links,
                ..body
            },
            owner,
        );
    });
}

#[test]
fn original_structural_finalization_retains_its_capability_and_empty_body_list() {
    let f = Fixture::new();
    let probe = Probe::continuing();
    f.with_ready(&probe, 256, |prepared, assembly, _body, owner| {
        let finalized =
            finalize_target_bound_types_with_work_v1(&prepared, &assembly, &[], owner).unwrap();
        drop(prepared);
        drop(assembly);
        assert!(
            publish_target_bound_types_with_work_v1(finalized, owner)
                .unwrap()
                .body_links()
                .is_empty()
        );
    });
    f.with_ready(&probe, 256, |prepared, assembly, body, owner| {
        let profile = GeneratedBodyProfileV1 {
            mode: GeneratedBodyProfileModeV1::Structural,
            factory_link: None,
            ..*body.profile
        };
        let structural = GeneratedBodyAdmissionV1 {
            profile: &profile,
            factories: &[],
            definitions: &[],
            emissions: &[],
            links: &[],
            ..body
        };
        let finalized = finalize_generated_target_bound_types_with_work_v1(
            &prepared,
            &assembly,
            &[],
            &structural,
            owner,
        )
        .unwrap();
        drop(prepared);
        drop(assembly);
        assert!(
            publish_target_bound_types_with_work_v1(finalized, owner)
                .unwrap()
                .body_links()
                .is_empty()
        );
    });
}
