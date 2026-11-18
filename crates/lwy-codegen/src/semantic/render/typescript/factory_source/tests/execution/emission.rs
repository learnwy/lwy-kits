use super::*;
#[test]
fn nominal_make_uses_original_binder_and_records_the_actual_nested_body() {
    fixture(|input, owner| {
        let actual = emit(input, owner).unwrap();
        let source = std::str::from_utf8(&actual.file.bytes).unwrap();
        assert!(source.contains("private constructor(root:Values.Value<RecordValue>)"));
        assert!(source.contains("#root in value"));
        assert!(source.contains("binder.record<RecordValue,readonly [Flag]>"));
        assert!(source.contains("fields:[r0.value.representation],wrapper:recordWrapper"));
        assert!(source.contains("const selectedHelper=recordBinding.value.make"));
        assert!(source.contains("const definition={...selectedDefinition,helpers:[helper]}"));
        assert!(source.contains("binder.arguments(definition.arguments)"));
        assert!(source.contains("scope.use(helper)"));
        assert!(source.contains("\"makeRecord\":p0.value"));
        let entry = &actual.entries[0];
        let body = &source
            [entry.implementation.span.start as usize..entry.implementation.span.end as usize];
        assert_eq!(
            body,
            "function recordBody(c:Context,p0:Flag):CallResult<RecordValue>{return invoke(c,p0);}\n"
        );
        assert!(actual.declaration.span.start < entry.implementation.span.start);
        assert!(entry.implementation.span.end < actual.declaration.span.end);
        assert_eq!(entry.member_path, ["makeRecord", "compiler"]);
        assert!(
            actual
                .mappings
                .iter()
                .any(|map| map.generated == entry.implementation.span
                    && map.artifact_content == actual.file.content
                    && map.origins == [OriginId(2)])
        );
        let record_symbol = actual
            .symbols
            .iter()
            .find(|symbol| symbol.key.ty == TypeId(2))
            .unwrap();
        let record_binding = actual
            .bindings
            .iter()
            .find(|binding| binding.target == record_symbol.target)
            .unwrap();
        assert!(
            source[record_binding.declaration_start as usize
                ..record_binding.declaration_end as usize]
                .contains("export class RecordValue")
        );
        assert_eq!(record_binding.origin, OriginId(2));
        assert!(!source.contains("declare function"));
    });
}

#[test]
fn duplicate_lexical_binding_reports_both_declaration_origins() {
    fixture(|input, owner| {
        let mut conflicting = FactoryInput {
            shared_types: None,
            omit_imports: false,
            profile_name: "RecordValue",
            ..*input
        };
        conflicting.origin = OriginId(7);
        let error = emit(&conflicting, owner).err().unwrap();
        let SourceTypeRenderErrorV1::Rejected(rejection) = error else {
            panic!("expected name rejection");
        };
        assert_eq!(rejection.code, RenderRejectCode::NameCollision);
        assert!(
            rejection
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.origin == Some(OriginId(2))
                    && diagnostic.related.contains(&OriginId(7)))
        );
    });
}

#[test]
fn a_forward_child_is_declared_before_its_record_recipe() {
    fixture(|input, owner| {
        let original = input.families.types;
        let reversed = [
            NativeType {
                source: original[1].source,
                name: original[1].name,
                binding: original[1].binding,
                wrapper: original[1].wrapper,
            },
            NativeType {
                source: original[0].source,
                name: original[0].name,
                binding: original[0].binding,
                wrapper: original[0].wrapper,
            },
        ];
        let families = FamilyInput {
            support: &[],
            types: &reversed,
            representations_name: input.families.representations_name,
            namespaces: NativeNamespaces {
                runtime: "Runtime",
                values: "Values",
                standard: "Standard",
            },
        };
        let candidate = FactoryInput {
            shared_types: None,
            omit_imports: false,
            families: &families,
            ..*input
        };
        let actual = emit(&candidate, owner).unwrap();
        let source = std::str::from_utf8(&actual.file.bytes).unwrap();
        let forward = source.find("binder.declareValue<Flag>").unwrap();
        let record = source.find("binder.record<RecordValue").unwrap();
        assert!(forward < record);
        assert!(source.contains("fields:[r1.value.representation]"));
        assert!(source.contains("r0.value.define(recordBinding.value.representation)"));
    });
}

#[test]
fn a_make_entry_cannot_be_relabelled_as_a_clone_port() {
    fixture(|input, owner| {
        let entries = [LeafFactoryEntry {
            port: LeafPort::Family {
                ty: TypeId(2),
                member: FamilyMember::Clone,
            },
            ..input.entries[0]
        }];
        let candidate = FactoryInput {
            shared_types: None,
            omit_imports: false,
            entries: &entries,
            ..*input
        };
        assert!(
            matches!(emit(&candidate, owner), Err(SourceTypeRenderErrorV1::Rejected(error))
            if error.code == RenderRejectCode::ContractMismatch)
        );
    });
}

#[test]
fn a_clone_signature_must_borrow_its_actual_family_value() {
    fixture(|input, owner| {
        let FactoryEntryBasis::TypeOperation(original) = input.entries[0].basis else {
            panic!("type-operation fixture");
        };
        // Both the expected key and port label say Clone, but the carried
        // signature still has the record constructor's Bool parameter.
        let operation = TypeOperationV1 {
            role: ValueOperationRoleV1::Clone,
            ..original.clone()
        };
        let entries = [LeafFactoryEntry {
            basis: FactoryEntryBasis::TypeOperation(&operation),
            port: LeafPort::Family {
                ty: operation.type_id,
                member: FamilyMember::Clone,
            },
            ..input.entries[0]
        }];
        let candidate = FactoryInput {
            entries: &entries,
            ..*input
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
