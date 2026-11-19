use super::*;

#[test]
fn constructor_argument_types_cannot_be_changed_in_both_adapter_tables() {
    for kind in 0..5 {
        fixture(|input, owner| {
            let original = input.families.types;
            let StorageIr::Root(RootPayload::Record { identity, fields }) =
                &original[1].source.storage
            else {
                panic!("nominal fixture");
            };
            let children = [TypeId(1)];
            let cases = [UnionCase {
                name: "value".into(),
                tag: "value".into(),
                fields: fields.to_vec(),
                constructor_visibility: Visibility::Public,
            }];
            let storage = match kind {
                0 => StorageIr::Root(RootPayload::Tuple(&children)),
                1 => StorageIr::Root(RootPayload::Newtype {
                    identity,
                    underlying: TypeId(1),
                }),
                2 => StorageIr::Root(RootPayload::Union {
                    identity,
                    cases: &cases,
                }),
                _ => StorageIr::Root(RootPayload::Sum(SumStorage::Option { value: TypeId(1) })),
            };
            let source = TypeIr {
                id: TypeId(2),
                origin: OriginId(2),
                storage,
            };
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
                representations_name: input.families.representations_name,
                namespaces: NativeNamespaces {
                    runtime: "Runtime",
                    values: "Values",
                    standard: "Standard",
                },
            };
            let candidate = FactoryInput {
                families: &families,
                ..*input
            };
            let FactoryEntryBasis::TypeOperation(original) = input.entries[0].basis else {
                panic!("operation fixture");
            };
            let member = match kind {
                2 => FamilyMember::Case(0),
                3 => FamilyMember::Present,
                4 => FamilyMember::Empty,
                _ => FamilyMember::Make,
            };
            let mut operation = original.clone();
            operation.role = if kind >= 2 {
                ValueOperationRoleV1::CaseMake
            } else {
                ValueOperationRoleV1::Make
            };
            operation.visibility = TargetVisibilityV1::OwnerModule;
            operation.member = if kind == 2 {
                Some("value".into())
            } else {
                None
            };
            if kind == 4 {
                operation.signature.parameters.clear();
                operation.ownership.clear();
            }
            // Positive control uses the actual Bool child, independent of the
            // adapter's expected and observed signature records.
            crate::semantic::render::typescript::factory::factory_source::checks::member_signature::check(
                &candidate,
                TypeId(2),
                member,
                &operation,
                owner,
            )
            .unwrap();
            if kind == 4 {
                operation
                    .signature
                    .parameters
                    .push(original.signature.parameters[0].clone());
                operation.ownership.push(original.ownership[0]);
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
            let candidate = FactoryInput {
                entries: &entries,
                ..candidate
            };
            assert!(matches!(
                emit(&candidate, owner),
                Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
                    code: RenderRejectCode::ContractMismatch,
                    ..
                }))
            ));
        });
    }
}
