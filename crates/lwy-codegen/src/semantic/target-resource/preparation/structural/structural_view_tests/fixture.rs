use super::*;
pub(in crate::semantic::target_resource) fn ordinary() -> (
    TypeEmissionRequest,
    TargetRenderOptionsV1,
    RenderValidationContext,
) {
    let mut request = request();
    let declaration = symbol("Effect", DeclarationKind::Record);
    request.module_names.push(ModuleName {
        module: declaration.module.clone(),
        target: vec!["fixture".into()],
    });
    request.graph.nodes.push(TypeNode {
        id: TypeId(90),
        origin: OriginId(1),
        derives: vec![],
        shape: TypeShape::LibraryOpaque {
            identity: ConcreteTypeIdentity {
                declaration: declaration.clone(),
                type_arguments: vec![TypeId(17)],
                const_arguments: vec![],
                argument_order: vec![crate::semantic::graph::NominalArgumentV1::Type],
            },
            role: OpaqueRole::Effect,
            arguments: vec![TypeId(17)],
            representation_contract: revision("effect"),
        },
    });
    request.graph.roots.push(TypeId(90));
    let signature = DeclSignature {
        type_parameters: vec![],
        const_parameters: vec![],
        codec_profile_parameters: vec![],
        parameters: vec![],
        returns: DeclType::Tuple(vec![]),
        return_ownership: ReturnOwnership::Value,
        call_mode: DeclCallMode::Sync,
        effects: vec![],
    };
    let requirement = HelperRequirement {
        contract_id: "fixture-helper".into(),
        revision: revision("helper"),
        symbols: vec!["make".into()],
    };
    request.helper_contracts.push(HelperContract {
        id: requirement.contract_id.clone(),
        revision: requirement.revision.clone(),
        public_entry: "fixture/helper".into(),
        symbols: vec![HelperSymbol {
            id: "make".into(),
            signature: signature.clone(),
            abi: None,
        }],
        algorithm_revision: revision("algorithm"),
        data_revisions: vec![],
        catalogue_leaves: vec!["fixture.helper".into()],
        transitive: vec![],
    });
    let package = NativePackageRef {
        ecosystem: PackageEcosystemV1::Npm,
        identity: "fixture".into(),
        version: "1.0.0".into(),
        content: digest(b"package"),
        public_entry: "fixture".into(),
    };
    let mut helper_package = package.clone();
    helper_package.public_entry = "fixture/helper".into();
    let helper = TargetHelperBindingV1 {
        requirement,
        symbol_id: "make".into(),
        declaration: signature,
        target: TargetSymbol {
            package: helper_package.clone(),
            module: vec!["fixture".into()],
            name: "make".into(),
            kind: TargetSymbolKindV1::Function,
        },
        abi: BoundaryAbi::LanguageModule {
            contract: revision("boundary"),
        },
        convention: TargetConventionV1::Leaf,
        contract: revision("binding-contract"),
    };
    let options = TargetRenderOptionsV1 {
        package: TargetPackagePlanV1 {
            profile: ProfileId {
                id: "fixture".into(),
                revision: revision("profile"),
            },
            package,
            module_roots: vec![],
            dependencies: vec![helper_package],
            symbol_limit: 256,
        },
        bindings: vec![helper.clone()],
        opaque: vec![OpaqueBindingV1 {
            declaration: declaration.clone(),
            role: OpaqueRole::Effect,
            representation: revision("effect"),
            type_arity: 1,
            operations: vec![helper],
        }],
        layouts: vec![FrameLayoutV1 {
            symbol: declaration.clone(),
            origin: OriginId(1),
            slots: vec![FrameSlotV1 {
                name: "value".into(),
                origin: OriginId(1),
                kind: FrameSlotKindV1::Value(TypeId(17)),
            }],
        }],
    };
    let validation = RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![OpaqueDeclaration {
            declaration,
            role: OpaqueRole::Effect,
            type_arity: 1,
            const_arity: 0,
            representation_contract: revision("effect"),
        }],
    };
    (request, options, validation)
}
