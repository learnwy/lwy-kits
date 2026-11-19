use super::*;
#[test]
fn source_release_returns_unit_only_after_the_genuine_void_port_completed() {
    fixture(|input, owner| {
        let unit = TypeIr {
            id: TypeId(3),
            origin: OriginId(3),
            storage: StorageIr::Scalar(ScalarStorage::UnitToken),
        };
        let original = input.families.types;
        let native_types = [
            NativeType {
                source: original[0].source,
                name: original[0].name,
                binding: original[0].binding,
                wrapper: original[0].wrapper,
            },
            NativeType {
                source: original[1].source,
                name: original[1].name,
                binding: original[1].binding,
                wrapper: original[1].wrapper,
            },
            NativeType {
                source: &unit,
                name: "Nothing",
                binding: "unitBinding",
                wrapper: "unusedUnitWrapper",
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
            panic!("type-operation fixture");
        };
        let operation = TypeOperationV1 {
            role: ValueOperationRoleV1::Release,
            target: EmittedSymbol {
                name: "releaseRecord".into(),
                ..original.target.clone()
            },
            signature: ConcreteTargetSignatureV1 {
                parameters: vec![TargetParameterV1 {
                    r#type: TargetTypeRefV1::Graph(TypeId(2)),
                    ownership: Ownership::Own,
                }],
                returns: TargetTypeRefV1::Graph(TypeId(3)),
                ..original.signature.clone()
            },
            ownership: vec![Ownership::Own],
            ..original.clone()
        };
        let implementation = TargetSymbol {
            name: "releaseBody".into(),
            ..input.entries[0].implementation.clone()
        };
        let entries = [LeafFactoryEntry {
            basis: FactoryEntryBasis::TypeOperation(&operation),
            implementation: &implementation,
            member: "releaseRecord",
            port: LeafPort::Family {
                ty: TypeId(2),
                member: FamilyMember::Release,
            },
            ..input.entries[0]
        }];
        let references = [
            TargetTypeRefV1::Graph(TypeId(2)),
            TargetTypeRefV1::Graph(TypeId(3)),
        ];
        let types = [
            TypeName {
                reference: &references[0],
                local: "RecordValue",
            },
            TypeName {
                reference: &references[1],
                local: "Nothing",
            },
        ];
        let candidate = FactoryInput {
            shared_types: None,
            omit_imports: false,
            entries: &entries,
            types: &types,
            families: &families,
            ..*input
        };
        let actual = emit(&candidate, owner).unwrap();
        let source = std::str::from_utf8(&actual.file.bytes).unwrap();
        let entry = &actual.entries[0];
        let body = &source
            [entry.implementation.span.start as usize..entry.implementation.span.end as usize];
        assert!(source.contains("const selectedHelper=recordBinding.value.release"));
        assert!(source.contains("Runtime.RegisteredReleaseV1<RecordValue,Nothing>"));
        assert!(
            source.contains("binder.release<RecordValue,Nothing>(definition,plan.value,helper,")
        );
        assert!(
            body.contains(
                "return released.kind===\"halted\"?released:Values.completed(Values.UNIT)"
            )
        );
        // The synthetic fixture's unrelated adapter signature cannot become the
        // actual emitted release signature by being copied as an output oracle.
        let ActualFactorySignature::TypeOperation(signature) = actual.signature(entry) else {
            panic!("actual API signature");
        };
        assert_eq!(signature.read().parameters[0].ownership, Ownership::Own);
        assert_eq!(signature.read().returns, TargetTypeRefV1::Graph(TypeId(3)));
    });
}

#[test]
fn an_unresolved_library_result_cannot_be_relabelled_as_source_unit() {
    fixture(|input, owner| {
        let reference = TargetTypeRefV1::Library {
            declaration: frame(),
            arguments: vec![],
        };
        assert!(matches!(
            crate::semantic::render::typescript::factory::factory_source::checks::unit::check(
                &reference, input, owner
            ),
            Err(SourceTypeRenderErrorV1::Rejected(_))
        ));
    });
}
