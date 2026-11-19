//! Independently stated producer facts and selection; no emitted target authority.
use super::*;
use lwy_codegen::semantic::{graph::*, request::*};

struct NoGeneratedArtifacts;
impl TargetArtifactBytesV1 for NoGeneratedArtifacts {
    fn get(&self, _: &str) -> Option<&[u8]> {
        panic!("ordinary preparation must not consult generated artifacts")
    }
}

pub(in crate::bound_preparation) fn with_case(
    kind: TargetSymbolKindV1,
    run: impl FnOnce(
        &TargetBindingPlanV1,
        &TargetBindingPreContextV1<'_>,
        &mut SourceTargetWorkV1<'_, '_>,
    ),
) {
    let (mut request, _, projection) = crate::baseline::fixture(None);
    let source = symbol("identity", DeclarationKind::Function);
    let source_type = ty("Bool");
    let signature = DeclSignature {
        type_parameters: vec![],
        const_parameters: vec![],
        codec_profile_parameters: vec![],
        parameters: vec![ParameterDecl {
            name: "value".into(),
            ty: source_type.clone(),
            ownership: Ownership::Value,
        }],
        returns: source_type.clone(),
        return_ownership: ReturnOwnership::Value,
        call_mode: DeclCallMode::Sync,
        effects: vec![],
    };
    let mut key = ConcreteBindingKeyV1 {
        operation: OperationIdentityV1::Declaration(source.clone()),
        arguments: vec![],
        signature: signature.clone(),
        finite_call: FiniteCallV1::Ordinary,
    };
    key.signature.parameters[0].name = "p0".into();
    let contract = revision("lwy.app.target-binding");
    let mut package = target_package();
    let native = (kind == TargetSymbolKindV1::ExportedCSymbol).then(crate::support::abi);
    if native.is_some() {
        request.dialect = Dialect::Rust;
        package.package.ecosystem = PackageEcosystemV1::Cargo;
        package.package.identity = "synthetic-binding-native".into();
        package.package.public_entry = "synthetic_binding_native::operations".into();
        package.profile.id = "synthetic-native-profile".into();
    }
    package.profile.revision = projection.binding.profile.clone();
    let abi = match &native {
        Some(contract) => BoundaryAbi::Native {
            contract: contract.clone(),
        },
        None => BoundaryAbi::LanguageModule {
            contract: contract.clone(),
        },
    };
    let helper = HelperContract {
        id: "fixture-helper".into(),
        revision: revision("fixture-helper"),
        public_entry: package.package.public_entry.clone(),
        symbols: vec![HelperSymbol {
            id: "operation".into(),
            signature: signature.clone(),
            abi: native,
        }],
        algorithm_revision: request.graph.semantics.clone(),
        data_revisions: vec![],
        catalogue_leaves: vec!["fixture/identity".into()],
        transitive: vec![],
    };
    let requirement = HelperRequirement {
        contract_id: helper.id.clone(),
        revision: helper.revision.clone(),
        symbols: vec!["operation".into()],
    };
    request.helper_contracts = vec![helper];
    let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let module = vec!["operations".into()];
    let allocated = allocate_target_binding_symbols_with_work_v1(
        &request,
        "fixture/identity",
        &key,
        TargetConventionV1::Leaf,
        &BindingSymbolLocationV1 {
            package: &package.package,
            module: &module,
            kind,
            token_limit: 100_000,
            qualified_limit: 200_000,
        },
        &package,
        &[],
        &[OriginId(1)],
        &mut owner,
    )
    .unwrap();
    let selection = TargetHelperBindingV1 {
        requirement: requirement.clone(),
        symbol_id: "operation".into(),
        declaration: signature.clone(),
        target: allocated.primary,
        abi: abi.clone(),
        convention: TargetConventionV1::Leaf,
        contract: contract.clone(),
    };
    let index = [LeafDispositionV1 {
        leaf: "fixture/identity".into(),
        source: BuiltinSourceRef::Symbol(source.clone()),
        semantics: request.graph.semantics.clone(),
        disposition: LeafDispositionKindV1::CallableTemplate {
            declaration: source.clone(),
            signature: signature.clone(),
        },
        requirements: vec![requirement.clone()],
        origin: OriginId(1),
    }];
    let result = TargetTypeRefV1::Graph(TypeId(17));
    let candidate = TargetBindingPlanV1 {
        schema: "lwy.target-binding-plan".into(),
        major: 1,
        minor: 0,
        contract: contract.clone(),
        binding: projection.binding.clone(),
        library: package_source(),
        bundle_content: digest(b"synthetic admitted bundle"),
        index: index.to_vec(),
        instances: vec![BindingInstanceV1 {
            leaf: "fixture/identity".into(),
            key: key.clone(),
            signature_basis: SignatureBasisV1::DeclarationSignature(signature.clone()),
            normalized_signature: signature.clone(),
            visibility: TargetVisibilityV1::Public,
            convention: TargetConventionV1::Leaf,
            selection: selection.clone(),
            roles: allocated
                .roles
                .into_iter()
                .map(|(role, target)| BindingRoleV1 {
                    role,
                    target,
                    abi: abi.clone(),
                    signature: BindingEntrySignatureV1 {
                        context: BindingEntryContextV1::Call,
                        parameters: vec![BindingParameterV1::Source {
                            r#type: result.clone(),
                            ownership: Ownership::Value,
                        }],
                        returns: BindingReturnV1::Call {
                            result: result.clone(),
                            ownership: ReturnOwnership::Value,
                        },
                    },
                })
                .collect(),
            control: None,
            requirements: vec![requirement.clone()],
            origins: vec![OriginId(1)],
        }],
    };
    // All expected facts/selection below come from the independent locals above.
    // Negative tests mutate only candidate; this context remains unchanged.
    let leaves = ["fixture/identity".to_owned()];
    let builtins = [BindingBuiltinInputV1 {
        leaf: "fixture/identity",
        source: &index[0].source,
        category: BindingBuiltinCategoryV1::Function,
        static_only: false,
        signature: Some(&signature),
        semantics: &request.graph.semantics,
        requirements: &index[0].requirements,
    }];
    let parameters = [TargetParameterV1 {
        r#type: result.clone(),
        ownership: Ownership::Value,
    }];
    let operations = [BindingOperationInputV1 {
        leaf: "fixture/identity",
        key: &key,
        signature: &signature,
        visibility: TargetVisibilityV1::Public,
        parameters: &parameters,
        result: &result,
        control: None,
        requirements: &[],
        runtime_required: false,
        accepts_callable: false,
    }];
    let declarations = [BindingDeclarationInputV1 {
        declaration: &source,
        formal_order: &[],
        type_arguments: &[],
        length_arguments: &[],
        profile_arguments: &[],
        intrinsic_effects: None,
        self_type: None,
    }];
    let types = [BindingTypeInputV1 {
        source: &source_type,
        target: &result,
    }];
    let bool_symbol = symbol("Bool", DeclarationKind::BuiltinType);
    let scalars = [BindingScalarInputV1 {
        kind: ScalarKind::Bool,
        declaration: &bool_symbol,
    }];
    let array = symbol("Array", DeclarationKind::BuiltinType);
    let result_symbol = symbol("Result", DeclarationKind::Union);
    let size_error = symbol("SizeError", DeclarationKind::Enum);
    let library = package_source();
    let bundle_content = digest(b"synthetic admitted bundle");
    let facts = TargetBindingPreInputsV1 {
        contract: &contract,
        binding: &projection.binding,
        library: &library,
        bundle_content: &bundle_content,
        builtins: &builtins,
        constructors: &[],
        native_events: &[],
        index: &index,
        catalogue_leaves: &leaves,
        grammar_leaves: &leaves,
        resources: &[],
        operations: &operations,
        declarations: &declarations,
        types: &types,
        scalars: &scalars,
        array: &array,
        result: &result_symbol,
        size_error: &size_error,
        name_limits: BindingNameLimitsV1 {
            token: 100_000,
            qualified: 200_000,
            path: 1_000_000,
        },
        package: &package,
        helpers: &request.helper_contracts,
        finite_helpers: &[],
        occupied: &[],
        dependency_artifacts: &NoGeneratedArtifacts,
    };
    let structural = TargetRenderOptionsV1 {
        package: package.clone(),
        bindings: vec![selection],
        opaque: vec![],
        layouts: vec![],
    };
    let resource_inputs = TargetResourceInputsV1 {
        declarations: vec![
            DeclarationBindingV1 {
                symbol: bool_symbol.clone(),
                origin: OriginId(1),
                body: DeclarationBodyV1::Type {
                    type_parameters: vec![],
                    const_parameters: vec![],
                    codec_profile_parameters: vec![],
                },
            },
            DeclarationBindingV1 {
                symbol: source.clone(),
                origin: OriginId(1),
                body: DeclarationBodyV1::Callable {
                    signature: signature.clone(),
                },
            },
        ],
        support_types: vec![],
    };
    let validation = RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    let context = TargetBindingPreContextV1 {
        internal_hasher: None,
        request: &request,
        structural: &structural,
        binding: &projection.binding,
        resource_inputs: &resource_inputs,
        validation: &validation,
        facts: &facts,
        artifact_path: "binding.json",
    };
    run(&candidate, &context, &mut owner);
}

fn package_source() -> PackageInstanceId {
    crate::fixture::package()
}
