use super::*;
#[path = "syntax-rules.rs"]
mod rules;
impl SyntaxFixture {
    pub fn new(rule: SyntaxRuleV1, empty: bool) -> Self {
        let (mut request, mut types, mut projection) = crate::baseline::fixture(None);
        let mut package = target_package();
        package.profile.revision = projection.binding.profile.clone();
        let rules::RuleData {
            signature,
            mut args,
            finite,
            leaf,
            production,
            allowed,
            nodes,
            maps,
            scalars,
            constructors,
        } = rules::rule_data(rule, empty, &mut request);
        let array = symbol("Array", DeclarationKind::BuiltinType);
        let result = symbol("Result", DeclarationKind::Union);
        let size_error = symbol("SizeError", DeclarationKind::Enum);
        let unit = ty("Unit");
        request.graph.nodes = nodes;
        request.graph.roots = vec![TypeId(17)];
        let contract = revision("lwy.app.target-binding");
        let grammar = SourceResourceRefV1 {
            path: "contracts/grammar-interface-freeze.md".into(),
            content: digest(b"synthetic grammar"),
        };
        let intrinsic = SourceResourceRefV1 {
            path: "admission-rules.json".into(),
            content: digest(b"synthetic intrinsic rules"),
        };
        let mut resources = vec![grammar.clone()];
        if rule == SyntaxRuleV1::FormatInterpolate {
            resources.push(intrinsic.clone());
        }
        let basis = SyntaxBasisV1 {
            library: package_source(),
            source: SyntaxSourceRefV1::Syntax {
                production: production.into(),
            },
            semantics: request.graph.semantics.clone(),
            grammar,
            intrinsic_rules: if rule == SyntaxRuleV1::FormatInterpolate {
                Some(intrinsic)
            } else {
                None
            },
            projection: contract.clone(),
        };
        let key = ConcreteBindingKeyV1 {
            operation: OperationIdentityV1::SyntaxFinite {
                basis: basis.clone(),
                rule,
            },
            arguments: std::mem::take(&mut args),
            signature: signature.clone(),
            finite_call: finite,
        };
        let dep = HelperContract {
            id: "lifecycle".into(),
            revision: revision("lifecycle"),
            public_entry: package.package.public_entry.clone(),
            symbols: vec![HelperSymbol {
                id: "operation".into(),
                signature: DeclSignature {
                    parameters: vec![],
                    returns: unit.clone(),
                    ..signature.clone()
                },
                abi: None,
            }],
            algorithm_revision: request.graph.semantics.clone(),
            data_revisions: vec![],
            catalogue_leaves: vec!["synthetic/lifecycle".into()],
            transitive: vec![],
        };
        let dep_req = HelperRequirement {
            contract_id: dep.id.clone(),
            revision: dep.revision.clone(),
            symbols: vec!["operation".into()],
        };
        request.helper_contracts = vec![dep];
        let body = FiniteHelperBodyV1 {
            schema: "lwy.finite-syntax-helper".into(),
            major: 1,
            minor: 0,
            contract: contract.clone(),
            leaf: leaf.into(),
            key: key.clone(),
            public_entry: package.package.public_entry.clone(),
            signature: signature.clone(),
            algorithm_revision: request.graph.semantics.clone(),
            data_revisions: vec![],
            transitive: vec![dep_req.clone()],
        };
        let probe = Probe(
            std::cell::Cell::new(RenderControlStateV1::Continue),
            std::cell::Cell::new(0),
        );
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 256,
        };
        let dependencies = vec![dep_req.clone()];
        let (helper_contract, helper_requirement, artifact, target) = {
            let mut work = SourceTargetWorkV1::new(&request, &control, None).unwrap();
            let helper = finite_syntax_helper_with_work_v1(
                &request,
                &body,
                &FiniteSyntaxHelperInputsV1 {
                    contract: &contract,
                    package: &package,
                    implementation: &package.package,
                    dependencies: &dependencies,
                    path: "finite-helper.json",
                    origins: &[OriginId(1)],
                },
                &mut work,
            )
            .unwrap();
            let module = vec!["operations".into()];
            let target = allocate_target_binding_symbols_with_work_v1(
                &request,
                leaf,
                &key,
                TargetConventionV1::Leaf,
                &BindingSymbolLocationV1 {
                    package: &package.package,
                    module: &module,
                    kind: TargetSymbolKindV1::Function,
                    token_limit: 100_000,
                    qualified_limit: 200_000,
                },
                &package,
                &[],
                &[],
                &mut work,
            )
            .unwrap()
            .primary;
            (
                helper.contract().clone(),
                helper.requirement().clone(),
                helper.artifact().clone(),
                target,
            )
        };
        request.helper_contracts.push(helper_contract);
        types.rendered.files.push(artifact);
        let parameters = signature
            .parameters
            .iter()
            .map(|p| {
                let reference = maps.iter().find(|(ty, _)| *ty == p.ty).unwrap().1.clone();
                BindingParameterV1::Source {
                    r#type: reference,
                    ownership: p.ownership,
                }
            })
            .collect();
        let selection = TargetHelperBindingV1 {
            requirement: helper_requirement.clone(),
            symbol_id: "operation".into(),
            declaration: signature.clone(),
            target: target.clone(),
            abi: BoundaryAbi::LanguageModule {
                contract: contract.clone(),
            },
            convention: TargetConventionV1::Leaf,
            contract: contract.clone(),
        };
        let role = BindingRoleV1 {
            role: BindingRoleKindV1::Call,
            target: target.clone(),
            abi: selection.abi.clone(),
            signature: BindingEntrySignatureV1 {
                context: BindingEntryContextV1::Call,
                parameters,
                returns: BindingReturnV1::Call {
                    result: TargetTypeRefV1::Graph(TypeId(17)),
                    ownership: ReturnOwnership::Value,
                },
            },
        };
        let row = LeafDispositionV1 {
            leaf: leaf.into(),
            source: BuiltinSourceRef::Syntax {
                production: production.into(),
            },
            semantics: request.graph.semantics.clone(),
            disposition: LeafDispositionKindV1::SyntaxTemplate {
                basis,
                rules: allowed,
            },
            requirements: vec![],
            origin: OriginId(1),
        };
        let plan = TargetBindingPlanV1 {
            schema: "lwy.target-binding-plan".into(),
            major: 1,
            minor: 0,
            contract,
            binding: projection.binding.clone(),
            library: package_source(),
            bundle_content: digest(b"synthetic admitted syntax bundle"),
            index: vec![row],
            instances: vec![BindingInstanceV1 {
                leaf: leaf.into(),
                key,
                signature_basis: SignatureBasisV1::CheckedSyntax,
                normalized_signature: signature,
                visibility: TargetVisibilityV1::CompilerPrivate,
                convention: TargetConventionV1::Leaf,
                selection,
                roles: vec![role],
                control: None,
                requirements: vec![dep_req, helper_requirement],
                origins: vec![OriginId(1)],
            }],
        };
        projection.declarations = vec![
            declaration(array, 1, 1),
            declaration(result, 2, 0),
            declaration(size_error, 0, 0),
            declaration(symbol("Int32", DeclarationKind::BuiltinType), 0, 0),
            declaration(symbol("Bool", DeclarationKind::BuiltinType), 0, 0),
            declaration(symbol("String", DeclarationKind::BuiltinType), 0, 0),
            declaration(symbol("Unit", DeclarationKind::BuiltinType), 0, 0),
        ];
        let closure = target_definition_closure_v1(
            &request,
            &types.api,
            &TargetResourceInputsV1 {
                declarations: projection.declarations.clone(),
                support_types: vec![],
            },
            &control,
        )
        .unwrap();
        projection.definitions = closure.definitions;
        projection.type_map = closure.type_map;
        let span = types.rendered.files[0].bytes.len() as u64;
        types.rendered.files[0].bytes.extend_from_slice(
            format!(
                "function {}(c: CallContext): Call<Value> {{ throw syntheticFixture; }}\n",
                target.name
            )
            .as_bytes(),
        );
        types.rendered.files[0].content = digest(&types.rendered.files[0].bytes);
        Self {
            request,
            types,
            projection,
            plan,
            package,
            maps,
            scalars,
            constructors,
            body,
            dependencies,
            resources,
            span,
        }
    }
}
fn package_source() -> PackageInstanceId {
    crate::fixture::package()
}
