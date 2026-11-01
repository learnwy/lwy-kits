//! Selected helper contracts are separate from the expected emitted signature tables.
use super::*;
pub(super) fn bindings(
    request: &mut TypeEmissionRequest,
    runtime: &NativePackageRef,
    source: &[DeclSignature; 2],
) -> Vec<TargetHelperBindingV1> {
    let mut adapter = |id: &str, class: &str, member: &str, declaration: &DeclSignature| {
        let contract = HelperContract {
            id: id.into(),
            revision: revision(id),
            public_entry: runtime.public_entry.clone(),
            symbols: vec![HelperSymbol {
                id: id.into(),
                signature: declaration.clone(),
                abi: None,
            }],
            algorithm_revision: revision("algorithm"),
            data_revisions: vec![],
            catalogue_leaves: vec!["synthetic/native-support".into()],
            transitive: vec![],
        };
        let result = TargetHelperBindingV1 {
            requirement: HelperRequirement {
                contract_id: id.into(),
                revision: contract.revision.clone(),
                symbols: vec![id.into()],
            },
            symbol_id: id.into(),
            declaration: declaration.clone(),
            target: TargetSymbol {
                package: runtime.clone(),
                module: vec![class.into()],
                name: member.into(),
                kind: TargetSymbolKindV1::Function,
            },
            abi: BoundaryAbi::LanguageModule {
                contract: revision("adapter"),
            },
            convention: TargetConventionV1::Leaf,
            contract: revision("adapter"),
        };
        request.helper_contracts.push(contract);
        result
    };
    let result = vec![
        adapter(
            "native-wrapper",
            "GeneratedModuleBinderV1",
            "leaf",
            &source[0],
        ),
        adapter(
            "native-order",
            "SourceOrderBindingsV1",
            "compare",
            &source[0],
        ),
        adapter("native-debug", "SourceDebugBindingsV1", "debug", &source[1]),
        adapter(
            "native-bool",
            "GeneratedModuleBinderV1",
            "boolean",
            &source[0],
        ),
        adapter(
            "native-order-representation",
            "GeneratedModuleBinderV1",
            "nominalSum",
            &source[0],
        ),
        adapter(
            "native-limits-representation",
            "GeneratedModuleBinderV1",
            "record",
            &source[1],
        ),
        adapter(
            "native-result-representation",
            "GeneratedModuleBinderV1",
            "result",
            &source[1],
        ),
    ];
    drop(adapter);
    request.helper_contracts.sort_by(|a, b| a.id.cmp(&b.id));
    result
}
pub(super) fn body(
    request: &TypeEmissionRequest,
    bound: &TargetBoundRenderOptionsV1<'_>,
    base: &GeneratedBodyPreInputsV1<'_>,
    bindings: &[TargetHelperBindingV1],
    signatures: &[ConcreteTargetSignatureV1; 2],
    run: impl FnOnce(
        &TypeEmissionRequest,
        &TargetGeneratedBoundRenderOptionsV1<'_>,
        &RenderValidationContext,
    ),
    validation: &RenderValidationContext,
) {
    let representations = [
        GeneratedBodyRepresentationInputV1 {
            value: GeneratedBodyValueV1::TypeParameter(&signatures[0].parameters[0]),
            revision: &bindings[3].contract,
            binding: &bindings[3],
        },
        GeneratedBodyRepresentationInputV1 {
            value: GeneratedBodyValueV1::TypeReturn {
                r#type: &signatures[0].returns,
                ownership: ReturnOwnership::Value,
            },
            revision: &bindings[4].contract,
            binding: &bindings[4],
        },
        GeneratedBodyRepresentationInputV1 {
            value: GeneratedBodyValueV1::TypeParameter(&signatures[1].parameters[1]),
            revision: &bindings[5].contract,
            binding: &bindings[5],
        },
        GeneratedBodyRepresentationInputV1 {
            value: GeneratedBodyValueV1::TypeReturn {
                r#type: &signatures[1].returns,
                ownership: ReturnOwnership::Value,
            },
            revision: &bindings[6].contract,
            binding: &bindings[6],
        },
    ];
    let compare_positions = [representations[0], representations[0], representations[1]];
    let debug_positions = [representations[0], representations[2], representations[3]];
    let wrappers = [
        GeneratedBodyAdapterInputV1 {
            binding: &bindings[0],
            signature: GeneratedBodySignatureV1::TypeOperation(&signatures[0]),
            representations: &compare_positions,
        },
        GeneratedBodyAdapterInputV1 {
            binding: &bindings[0],
            signature: GeneratedBodySignatureV1::TypeOperation(&signatures[1]),
            representations: &debug_positions,
        },
    ];
    let helpers = [
        GeneratedBodyAdapterInputV1 {
            binding: &bindings[1],
            ..wrappers[0]
        },
        GeneratedBodyAdapterInputV1 {
            binding: &bindings[2],
            ..wrappers[1]
        },
    ];
    let compare_helpers = [helpers[0]];
    let debug_helpers = [helpers[1]];
    let factory = base.factories[0].export;
    let implementations = [
        TargetSymbol {
            name: "compareBoolBody".into(),
            ..factory.clone()
        },
        TargetSymbol {
            name: "debugBoolBody".into(),
            ..factory.clone()
        },
    ];
    let members = [
        vec!["compareBool".into(), "compiler".into()],
        vec!["debugBool".into(), "compiler".into()],
    ];
    let definitions = [
        GeneratedBodyDefinitionV1 {
            entry: GeneratedBodyEntryV1::TypeOperation {
                type_id: TypeId(17),
                role: ValueOperationRoleV1::Compare,
                member: None,
            },
            signature: GeneratedBodySignatureV1::TypeOperation(&signatures[0]),
            factory,
            implementation: &implementations[0],
            member_path: &members[0],
            wrapper: wrappers[0],
            helpers: &compare_helpers,
            control: None,
            origin: OriginId(1),
        },
        GeneratedBodyDefinitionV1 {
            entry: GeneratedBodyEntryV1::TypeOperation {
                type_id: TypeId(17),
                role: ValueOperationRoleV1::Debug,
                member: None,
            },
            signature: GeneratedBodySignatureV1::TypeOperation(&signatures[1]),
            factory,
            implementation: &implementations[1],
            member_path: &members[1],
            wrapper: wrappers[1],
            helpers: &debug_helpers,
            control: None,
            origin: OriginId(1),
        },
    ];
    let body = GeneratedBodyPreInputsV1 {
        definitions: &definitions,
        wrappers: &wrappers,
        helpers: &helpers,
        representations: &representations,
        contracts: &request.helper_contracts,
        ..*base
    };
    run(
        request,
        &TargetGeneratedBoundRenderOptionsV1 { bound, body: &body },
        validation,
    );
}
