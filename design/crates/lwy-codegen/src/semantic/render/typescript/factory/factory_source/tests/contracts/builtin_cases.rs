//! Closed builtin constructors cannot exchange their case name or payload ABI.
use super::*;

fn with_case(
    kind: usize,
    index: u32,
    run: impl FnOnce(&FactoryInput<'_, '_>, &mut SourceTargetWorkV1<'_, '_>),
) {
    fixture(|input, owner| {
        let sum = match kind {
            0 => SumStorage::Option { value: TypeId(1) },
            1 => SumStorage::Nullable { value: TypeId(1) },
            2 => SumStorage::Presence { value: TypeId(1) },
            3 => SumStorage::Result {
                value: TypeId(1),
                error: TypeId(1),
            },
            _ => SumStorage::Outcome {
                value: TypeId(1),
                error: TypeId(1),
            },
        };
        let cases: &[(&str, bool)] = match kind {
            0 => &[("none", false), ("some", true)],
            1 => &[("null", false), ("value", true)],
            2 => &[("absent", false), ("present", true)],
            3 => &[("ok", true), ("err", true)],
            _ => &[
                ("success", true),
                ("failure", true),
                ("denied", false),
                ("cancelled", false),
                ("deadline", false),
                ("unavailable", false),
            ],
        };
        let (name, payload) = cases[index as usize];
        let source = TypeIr {
            id: TypeId(2),
            origin: OriginId(2),
            storage: StorageIr::Root(RootPayload::Sum(sum)),
        };
        let original = input.families.types;
        let types = [
            NativeType {
                source: original[0].source,
                name: original[0].name,
                binding: original[0].binding,
                wrapper: original[0].wrapper,
            },
            NativeType {
                source: &source,
                name: original[1].name,
                binding: original[1].binding,
                wrapper: original[1].wrapper,
            },
        ];
        let families = FamilyInput {
            support: &[],
            types: &types,
            namespaces: NativeNamespaces {
                runtime: "Runtime",
                values: "Values",
                standard: "Standard",
            },
            representations_name: input.families.representations_name,
        };
        let FactoryEntryBasis::TypeOperation(original) = input.entries[0].basis else {
            panic!("operation fixture");
        };
        let mut operation = original.clone();
        operation.role = ValueOperationRoleV1::CaseMake;
        operation.member = Some(name.into());
        if !payload {
            operation.signature.parameters.clear();
            operation.ownership.clear();
        }
        let member = match kind {
            0..=2 => {
                if index == 0 {
                    FamilyMember::Empty
                } else {
                    FamilyMember::Present
                }
            }
            3 => {
                if index == 0 {
                    FamilyMember::Ok
                } else {
                    FamilyMember::Err
                }
            }
            _ => FamilyMember::Case(index),
        };
        let adapter = GeneratedBodyAdapterInputV1 {
            signature: GeneratedBodySignatureV1::TypeOperation(&operation.signature),
            ..input.entries[0].adapters.direct().unwrap().wrapper
        };
        let helpers = [adapter];
        let entries = [LeafFactoryEntry {
            basis: FactoryEntryBasis::TypeOperation(&operation),
            port: LeafPort::Family {
                ty: TypeId(2),
                member,
            },
            adapters: EmittedPorts::Direct {
                wrapper: adapter,
                helpers: &helpers,
            },
            ..input.entries[0]
        }];
        run(
            &FactoryInput {
                families: &families,
                entries: &entries,
                ..*input
            },
            owner,
        );
    });
}

#[test]
fn ordinary_builtin_cases_emit_scope_resolved_family_constructors() {
    for (kind, count) in [(0, 2), (1, 2), (2, 2), (3, 2), (4, 6)] {
        for index in 0..count {
            with_case(kind, index, |input, owner| {
                let actual = emit(input, owner).unwrap();
                let text = std::str::from_utf8(&actual.file.bytes).unwrap();
                assert!(text.contains("scope.use(helper)"));
                assert!(text.contains("return invoke(c"));
                assert!(
                    actual.entries.iter().any(
                        |entry| entry.implementation.span.start < entry.implementation.span.end
                    )
                );
            });
        }
    }
}

#[test]
fn builtin_case_name_and_payload_cannot_change_in_both_adapter_tables() {
    for (kind, index) in [(0, 0), (0, 1), (1, 1), (2, 0), (3, 1), (4, 0), (4, 5)] {
        for wrong_name in [true, false] {
            with_case(kind, index, |input, owner| {
                let FactoryEntryBasis::TypeOperation(original) = input.entries[0].basis else {
                    panic!("operation fixture");
                };
                let mut operation = original.clone();
                if wrong_name {
                    operation.member = Some("not_a_case".into());
                } else if operation.signature.parameters.is_empty() {
                    operation.signature.parameters.push(TargetParameterV1 {
                        r#type: TargetTypeRefV1::Graph(TypeId(1)),
                        ownership: Ownership::Borrow,
                    });
                    operation.ownership.push(Ownership::Borrow);
                } else {
                    operation.signature.parameters[0].r#type = TargetTypeRefV1::Graph(TypeId(2));
                }
                let adapter = GeneratedBodyAdapterInputV1 {
                    signature: GeneratedBodySignatureV1::TypeOperation(&operation.signature),
                    ..input.entries[0].adapters.direct().unwrap().wrapper
                };
                let helpers = [adapter];
                let entries = [LeafFactoryEntry {
                    basis: FactoryEntryBasis::TypeOperation(&operation),
                    adapters: EmittedPorts::Direct {
                        wrapper: adapter,
                        helpers: &helpers,
                    },
                    ..input.entries[0]
                }];
                assert!(matches!(
                    emit(
                        &FactoryInput {
                            entries: &entries,
                            ..*input
                        },
                        owner
                    ),
                    Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
                        code: RenderRejectCode::ContractMismatch,
                        ..
                    }))
                ));
            });
        }
    }
}
