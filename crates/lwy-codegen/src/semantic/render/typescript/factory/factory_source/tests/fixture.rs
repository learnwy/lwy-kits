use super::*;
pub(in crate::semantic::render::typescript) fn fixture(
    run: impl FnOnce(&FactoryInput<'_, '_>, &mut SourceTargetWorkV1<'_, '_>),
) {
    let mut request = crate::semantic::render::typescript::text::tests::request();
    request.limits.steps = 1_000_000;
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 16,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let native = |entry: &str| NativePackageRef {
        identity: "@learnwy/app-core".into(),
        public_entry: entry.into(),
        ..package()
    };
    let runtime = native("@learnwy/app-core/runtime");
    let values = native("@learnwy/app-core/values");
    let standard = native("@learnwy/app-core/std");
    let module = vec!["generated".into()];
    let path = "generated.ts".to_string();
    let export = TargetSymbol {
        package: package(),
        module: module.clone(),
        name: "createModule".into(),
        kind: TargetSymbolKindV1::Function,
    };
    let implementation = TargetSymbol {
        name: "recordBody".into(),
        ..export.clone()
    };
    let identity = ConcreteTypeIdentity {
        declaration: frame(),
        type_arguments: vec![],
        const_arguments: vec![],
        argument_order: vec![],
    };
    let fields = [RenderedField {
        name: "flag".into(),
        wire_name: "flag".into(),
        ty: TypeId(1),
        optional: false,
        visibility: Visibility::Public,
        origin: OriginId(2),
    }];
    let scalar = TypeIr {
        id: TypeId(1),
        origin: OriginId(1),
        storage: StorageIr::Scalar(ScalarStorage::Boolean),
    };
    let record = TypeIr {
        id: TypeId(2),
        origin: OriginId(2),
        storage: StorageIr::Root(RootPayload::Record {
            identity: &identity,
            fields: &fields,
        }),
    };
    let native_types = [
        NativeType {
            source: &scalar,
            name: "Flag",
            binding: "flagBinding",
            wrapper: "unusedFlagWrapper",
        },
        NativeType {
            source: &record,
            name: "RecordValue",
            binding: "recordBinding",
            wrapper: "recordWrapper",
        },
    ];
    let families = FamilyInput {
        support: &[],
        types: &native_types,
        namespaces: NativeNamespaces {
            runtime: "Runtime",
            values: "Values",
            standard: "Standard",
        },
        representations_name: "Representations",
    };
    let operation = TypeOperationV1 {
        type_id: TypeId(2),
        role: ValueOperationRoleV1::Make,
        member: None,
        target: EmittedSymbol {
            module,
            name: "makeRecord".into(),
            artifact: path.clone(),
        },
        signature: ConcreteTargetSignatureV1 {
            context: TargetContextV1::Call,
            parameters: vec![TargetParameterV1 {
                r#type: TargetTypeRefV1::Graph(TypeId(1)),
                ownership: Ownership::Borrow,
            }],
            returns: TargetTypeRefV1::Graph(TypeId(2)),
            return_ownership: ReturnOwnership::Value,
            convention: TargetConventionV1::Leaf,
        },
        visibility: TargetVisibilityV1::Public,
        ownership: vec![Ownership::Borrow],
        return_ownership: ReturnOwnership::Value,
    };
    // Synthetic port facts only exercise the emitter's independent record path.
    // They are deliberately not supplied to shared finalization or a consumer.
    let port_binding = TargetHelperBindingV1 {
        requirement: HelperRequirement {
            contract_id: "synthetic".into(),
            revision: revision("synthetic"),
            symbols: vec!["port".into()],
        },
        symbol_id: "port".into(),
        declaration: signature(),
        target: TargetSymbol {
            name: "syntheticPort".into(),
            ..export.clone()
        },
        abi: BoundaryAbi::LanguageModule {
            contract: revision("synthetic"),
        },
        convention: TargetConventionV1::Leaf,
        contract: revision("synthetic"),
    };
    let port = GeneratedBodyAdapterInputV1 {
        binding: &port_binding,
        signature: GeneratedBodySignatureV1::TypeOperation(&operation.signature),
        representations: &[],
    };
    let helper_ports = [port];
    let adapters = EmittedPorts::Direct {
        wrapper: port,
        helpers: &helper_ports,
    };
    let entries = [LeafFactoryEntry {
        basis: FactoryEntryBasis::TypeOperation(&operation),
        implementation: &implementation,
        member: "makeRecord",
        origin: OriginId(2),
        port: LeafPort::Family {
            ty: TypeId(2),
            member: FamilyMember::Make,
        },
        adapters,
    }];
    let references = [
        TargetTypeRefV1::Graph(TypeId(1)),
        TargetTypeRefV1::Graph(TypeId(2)),
    ];
    let types = [
        TypeName {
            reference: &references[0],
            local: "Flag",
        },
        TypeName {
            reference: &references[1],
            local: "RecordValue",
        },
    ];
    let imports = FactoryImports {
        runtime: &runtime,
        values: &values,
        standard: &standard,
        runtime_namespace: "Runtime",
        values_namespace: "Values",
        standard_namespace: "Standard",
        names: RuntimeNames {
            context: "Context",
            call: "CallResult",
            action: "Action",
            cleanup: "Cleanup",
        },
    };
    let registration_contract = revision("emitted-registration");
    run(
        &FactoryInput {
            native_options: None,
            native_members: &[],
            shared_types: None,
            omit_imports: false,
            export: &export,
            path: &path,
            profile_name: "ModuleProfile",
            entries_name: "ModuleEntries",
            entries: &entries,
            types: &types,
            imports: &imports,
            families: &families,
            type_source: &[],
            prepared_types: None,
            origin: OriginId(1),
            registration_contract: &registration_contract,
        },
        &mut owner,
    );
}
