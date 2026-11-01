use super::*;
#[test]
fn owner_only_compiler_members_are_not_exported_in_the_public_entries_type() {
    fixture(|input, owner| {
        let FactoryEntryBasis::TypeOperation(original) = input.entries[0].basis else {
            panic!("type-operation fixture");
        };
        let operation = TypeOperationV1 {
            visibility: TargetVisibilityV1::OwnerModule,
            ..original.clone()
        };
        let entries = [LeafFactoryEntry {
            basis: FactoryEntryBasis::TypeOperation(&operation),
            ..input.entries[0]
        }];
        let candidate = FactoryInput {
            shared_types: None,
            omit_imports: false,
            entries: &entries,
            ..*input
        };
        let actual = emit(&candidate, owner).unwrap();
        let source = std::str::from_utf8(&actual.file.bytes).unwrap();
        let start = source.find("export interface ModuleEntries").unwrap();
        let public_type = &source[start..actual.declaration.span.start as usize];
        assert!(!public_type.contains("\"makeRecord\""));
        // The complete actual compiler association still has its real body,
        // member and source span for privileged loader/finalizer admission.
        assert_eq!(actual.entries[0].member_path, ["makeRecord", "compiler"]);
        assert!(source.contains("\"makeRecord\":p0.value"));
        assert_eq!(actual.registration_contract, *input.registration_contract);
    });
}

#[test]
fn a_private_record_field_cannot_acquire_a_public_constructor_or_getter() {
    for member in [FamilyMember::Make, FamilyMember::Field(0)] {
        fixture(|input, owner| {
            let original = input.families.types;
            let StorageIr::Root(RootPayload::Record { identity, fields }) =
                &original[1].source.storage
            else {
                panic!("record fixture");
            };
            let mut fields = fields.to_vec();
            fields[0].visibility = Visibility::Private;
            let private = TypeIr {
                storage: StorageIr::Root(RootPayload::Record {
                    identity,
                    fields: &fields,
                }),
                id: original[1].source.id,
                origin: original[1].source.origin,
                derives: &[],
            };
            let native_types = [
                NativeType {
                    source: original[0].source,
                    name: original[0].name,
                    binding: original[0].binding,
                    wrapper: original[0].wrapper,
                },
                NativeType {
                    source: &private,
                    name: original[1].name,
                    binding: original[1].binding,
                    wrapper: original[1].wrapper,
                },
            ];
            let families = FamilyInput {
                support: &[],
                types: &native_types,
                representations_name: input.families.representations_name,
                namespaces: NativeNamespaces {
                    runtime: "Runtime",
                    values: "Values",
                    standard: "Standard",
                },
            };
            let FactoryEntryBasis::TypeOperation(original) = input.entries[0].basis else {
                panic!("operation fixture");
            };
            let getter = matches!(member, FamilyMember::Field(_));
            let operation = TypeOperationV1 {
                role: if getter {
                    ValueOperationRoleV1::Project
                } else {
                    ValueOperationRoleV1::Make
                },
                member: if getter { Some("flag".into()) } else { None },
                ..original.clone()
            };
            let entries = [LeafFactoryEntry {
                basis: FactoryEntryBasis::TypeOperation(&operation),
                port: LeafPort::Family {
                    ty: TypeId(2),
                    member,
                },
                ..input.entries[0]
            }];
            let candidate = FactoryInput {
                shared_types: None,
                omit_imports: false,
                entries: &entries,
                families: &families,
                ..*input
            };
            assert!(
                matches!(emit(&candidate, owner), Err(SourceTypeRenderErrorV1::Rejected(error))
                if error.code == RenderRejectCode::ContractMismatch)
            );
        });
    }
}
