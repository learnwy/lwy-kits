use super::*;

pub(in crate::semantic::target_binding_plan) fn rejects(
    prepared: &PreparedTargetBindingV1<'_>,
    assembly: &PreparedTargetTypesV1,
    body: &GeneratedBodyAdmissionV1<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) {
    assert!(matches!(
        finalize_generated_target_bound_types_with_work_v1(prepared, assembly, &[], body, owner),
        Err(SourceTypeRenderErrorV1::Rejected(_))
    ));
}

#[test]
fn complete_factory_body_wrapper_and_member_join_is_published_after_temporary_owners_end() {
    let f = Fixture::new();
    let probe = Probe::continuing();
    let output = f.with_ready(&probe, 256, |prepared, assembly, body, owner| {
        owner.unit().unwrap();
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
        publish_target_bound_types_with_work_v1(finalized, owner).unwrap()
    });
    let group = &output.body_links()[0];
    assert_eq!(group.factory().target.name, "createModule");
    let entry = &group.entries()[0];
    assert_eq!(entry.implementation().target.name, "makeBool");
    assert_eq!(entry.wrapper().binding().target.name, "wrapMake");
    assert_eq!(entry.member_path(), ["entries", "makeBool", "compiler"]);
    assert_eq!(entry.helpers()[0].binding().target.name, "boolMake");
    assert_eq!(
        entry.wrapper().representations()[0].binding().target.name,
        "boolRepresentation"
    );
    assert!(matches!(
        entry.entry(),
        GeneratedBodyEntryV1::TypeOperation {
            type_id: TypeId(17),
            role: ValueOperationRoleV1::Make,
            member: None
        }
    ));
    assert!(
        output
            .types()
            .rendered
            .files
            .iter()
            .any(|f| f.path == "factory.ts")
    );
}

#[test]
fn incomplete_foreign_duplicate_and_unapproved_products_never_finalize() {
    let f = Fixture::new();
    let probe = Probe::continuing();
    f.with_ready(&probe, 256, |prepared, assembly, body, owner| {
        rejects(
            &prepared,
            &assembly,
            &GeneratedBodyAdmissionV1 { links: &[], ..body },
            owner,
        );
        rejects(
            &prepared,
            &assembly,
            &GeneratedBodyAdmissionV1 {
                definitions: &[],
                ..body
            },
            owner,
        );
        rejects(
            &prepared,
            &assembly,
            &GeneratedBodyAdmissionV1 {
                emissions: &[],
                ..body
            },
            owner,
        );
        rejects(
            &prepared,
            &assembly,
            &GeneratedBodyAdmissionV1 {
                factories: &[],
                ..body
            },
            owner,
        );
        rejects(
            &prepared,
            &assembly,
            &GeneratedBodyAdmissionV1 {
                wrappers: &[],
                ..body
            },
            owner,
        );
        rejects(
            &prepared,
            &assembly,
            &GeneratedBodyAdmissionV1 {
                helpers: &[],
                ..body
            },
            owner,
        );
        rejects(
            &prepared,
            &assembly,
            &GeneratedBodyAdmissionV1 {
                representations: &[],
                ..body
            },
            owner,
        );
        rejects(
            &prepared,
            &assembly,
            &GeneratedBodyAdmissionV1 {
                contracts: &[],
                ..body
            },
            owner,
        );
        let duplicates = [body.links[0], body.links[0]];
        rejects(
            &prepared,
            &assembly,
            &GeneratedBodyAdmissionV1 {
                links: &duplicates,
                ..body
            },
            owner,
        );
        let duplicate_entries = [body.links[0].entries[0], body.links[0].entries[0]];
        let links = [GeneratedBodyLinkInputV1 {
            entries: &duplicate_entries,
            ..body.links[0]
        }];
        rejects(
            &prepared,
            &assembly,
            &GeneratedBodyAdmissionV1 {
                links: &links,
                ..body
            },
            owner,
        );
        let mut wrong_binding = body.links[0].binding.clone();
        wrong_binding.request.generation += 1;
        let links = [GeneratedBodyLinkInputV1 {
            binding: &wrong_binding,
            ..body.links[0]
        }];
        rejects(
            &prepared,
            &assembly,
            &GeneratedBodyAdmissionV1 {
                links: &links,
                ..body
            },
            owner,
        );
        let mut wrong_profile = body.links[0].profile.clone();
        wrong_profile.id = "foreign-profile".into();
        let links = [GeneratedBodyLinkInputV1 {
            profile: &wrong_profile,
            ..body.links[0]
        }];
        rejects(
            &prepared,
            &assembly,
            &GeneratedBodyAdmissionV1 {
                links: &links,
                ..body
            },
            owner,
        );
        let wrong_contract = fixture::revision("foreign-contract");
        let links = [GeneratedBodyLinkInputV1 {
            contract: &wrong_contract,
            ..body.links[0]
        }];
        rejects(
            &prepared,
            &assembly,
            &GeneratedBodyAdmissionV1 {
                links: &links,
                ..body
            },
            owner,
        );
        let profile = GeneratedBodyProfileV1 {
            factory_link: None,
            ..*body.profile
        };
        rejects(
            &prepared,
            &assembly,
            &GeneratedBodyAdmissionV1 {
                profile: &profile,
                ..body
            },
            owner,
        );
        let mut wrong_result = match body.links[0].entries[0].signature {
            GeneratedBodySignatureV1::TypeOperation(s) => s.clone(),
            _ => unreachable!(),
        };
        wrong_result.return_ownership = ReturnOwnership::Owned;
        let entries = [GeneratedBodyEntryLinkInputV1 {
            signature: GeneratedBodySignatureV1::TypeOperation(&wrong_result),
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
                links: &links,
                ..body
            },
            owner,
        );
        let entries = [GeneratedBodyEntryLinkInputV1 {
            helpers: &[],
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
                links: &links,
                ..body
            },
            owner,
        );
        // A changed actual IR association is independent of the candidate/expectation.
        let actual_members = vec!["entries".into(), "other".into(), "compiler".into()];
        let emissions = [GeneratedBodyEmissionV1 {
            member_path: &actual_members,
            ..body.emissions[0]
        }];
        rejects(
            &prepared,
            &assembly,
            &GeneratedBodyAdmissionV1 {
                emissions: &emissions,
                ..body
            },
            owner,
        );
        let actual = [GeneratedBodyEmissionV1 {
            wrapper: body.helpers[0],
            ..body.emissions[0]
        }];
        rejects(
            &prepared,
            &assembly,
            &GeneratedBodyAdmissionV1 {
                emissions: &actual,
                ..body
            },
            owner,
        );
    });
}
