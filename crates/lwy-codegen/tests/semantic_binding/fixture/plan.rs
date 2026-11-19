//! Synthetic neutral producer facts; no FRONT/LOWER or target execution authority.
use crate::fixture::*;
use lwy_codegen::semantic::{graph::*, request::*, target_binding_plan::*, target_types::*};
use lwy_codegen::semantic::{render_control::*, symbol::*, target_resource::*};
pub struct PlanFixture {
    pub request: TypeEmissionRequest,
    pub types: TargetTypesV1,
    pub projection: TargetResourceProjectionV1,
    pub plan: TargetBindingPlanV1,
    pub package: TargetPackagePlanV1,
    pub source_type: DeclType,
    pub source_symbol: RenderSymbolId,
    pub case: bool,
}
impl PlanFixture {
    pub fn new(case: bool) -> Self {
        let (request, types, projection) = crate::baseline::fixture(None);
        let source_type = if case {
            DeclType::Named {
                symbol: symbol("Flag", DeclarationKind::Enum),
                args: vec![],
            }
        } else {
            ty("Bool")
        };
        let mut signature = signature();
        signature.parameters = if case {
            vec![]
        } else {
            vec![lwy_codegen::semantic::request::ParameterDecl {
                name: "value".into(),
                ty: source_type.clone(),
                ownership: Ownership::Value,
            }]
        };
        signature.returns = source_type.clone();
        let source_symbol = symbol(
            if case { "FlagOn" } else { "identity" },
            if case {
                DeclarationKind::Case
            } else {
                DeclarationKind::Function
            },
        );
        let mut key = ConcreteBindingKeyV1 {
            operation: OperationIdentityV1::Declaration(source_symbol.clone()),
            arguments: vec![],
            signature: signature.clone(),
            finite_call: FiniteCallV1::Ordinary,
        };
        for (index, p) in key.signature.parameters.iter_mut().enumerate() {
            p.name = format!("p{index}");
        }
        let package = target_package();
        let module = vec!["operations".into()];
        let probe = Probe(
            std::cell::Cell::new(RenderControlStateV1::Continue),
            std::cell::Cell::new(0),
        );
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 256,
        };
        let target = {
            let mut work = SourceTargetWorkV1::new(&request, &control, None).unwrap();
            allocate_target_binding_symbols_with_work_v1(
                &request,
                "fixture/identity",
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
                &[OriginId(1)],
                &mut work,
            )
            .unwrap()
            .primary
        };
        let contract = HelperContract {
            id: "fixture-helper".into(),
            revision: revision("fixture-helper"),
            public_entry: package.package.public_entry.clone(),
            symbols: vec![HelperSymbol {
                id: "operation".into(),
                signature: signature.clone(),
                abi: None,
            }],
            algorithm_revision: request.graph.semantics.clone(),
            data_revisions: vec![],
            catalogue_leaves: vec!["fixture/identity".into()],
            transitive: vec![],
        };
        let requirement = HelperRequirement {
            contract_id: contract.id.clone(),
            revision: contract.revision.clone(),
            symbols: vec!["operation".into()],
        };
        let binding_contract = revision("lwy.app.target-binding");
        let selection = TargetHelperBindingV1 {
            requirement: requirement.clone(),
            symbol_id: "operation".into(),
            declaration: signature.clone(),
            target: target.clone(),
            abi: BoundaryAbi::LanguageModule {
                contract: binding_contract.clone(),
            },
            convention: TargetConventionV1::Leaf,
            contract: binding_contract.clone(),
        };
        let role = BindingRoleV1 {
            role: BindingRoleKindV1::Call,
            target,
            abi: selection.abi.clone(),
            signature: BindingEntrySignatureV1 {
                context: BindingEntryContextV1::Call,
                parameters: signature
                    .parameters
                    .iter()
                    .map(|_| BindingParameterV1::Source {
                        r#type: TargetTypeRefV1::Graph(TypeId(17)),
                        ownership: Ownership::Value,
                    })
                    .collect(),
                returns: BindingReturnV1::Call {
                    result: TargetTypeRefV1::Graph(TypeId(17)),
                    ownership: ReturnOwnership::Value,
                },
            },
        };
        let row = LeafDispositionV1 {
            leaf: "fixture/identity".into(),
            source: BuiltinSourceRef::Symbol(source_symbol.clone()),
            semantics: request.graph.semantics.clone(),
            disposition: LeafDispositionKindV1::CallableTemplate {
                declaration: source_symbol.clone(),
                signature: signature.clone(),
            },
            requirements: vec![requirement.clone()],
            origin: OriginId(1),
        };
        let plan = TargetBindingPlanV1 {
            schema: "lwy.target-binding-plan".into(),
            major: 1,
            minor: 0,
            contract: binding_contract,
            binding: projection.binding.clone(),
            library: package_source(),
            bundle_content: digest(b"synthetic admitted bundle"),
            index: vec![row],
            instances: vec![BindingInstanceV1 {
                leaf: "fixture/identity".into(),
                key,
                signature_basis: SignatureBasisV1::DeclarationSignature(signature.clone()),
                normalized_signature: signature,
                visibility: TargetVisibilityV1::Public,
                convention: TargetConventionV1::Leaf,
                selection,
                roles: vec![role],
                control: None,
                requirements: vec![requirement],
                origins: vec![OriginId(1)],
            }],
        };
        let mut fixture = Self {
            request,
            types,
            projection,
            plan,
            package,
            source_type,
            source_symbol,
            case,
        };
        fixture.request.helper_contracts = vec![contract];
        fixture.package.profile.revision = fixture.projection.binding.profile.clone();
        fixture.rebuild();
        fixture
    }
    pub fn rebuild(&mut self) {
        let instance = &self.plan.instances[0];
        let signature = &instance.normalized_signature;
        let DeclType::Named {
            symbol: ty_symbol, ..
        } = &self.source_type
        else {
            unreachable!()
        };
        self.projection.declarations = vec![
            DeclarationBindingV1 {
                symbol: ty_symbol.clone(),
                origin: OriginId(1),
                body: DeclarationBodyV1::Type {
                    type_parameters: vec![],
                    const_parameters: vec![],
                    codec_profile_parameters: vec![],
                },
            },
            DeclarationBindingV1 {
                symbol: self.source_symbol.clone(),
                origin: OriginId(1),
                body: DeclarationBodyV1::Callable {
                    signature: signature.clone(),
                },
            },
        ];
        if self.case {
            self.request.module_names = vec![lwy_codegen::semantic::request::ModuleName {
                module: ty_symbol.module.clone(),
                target: vec!["fixture".into()],
            }];
            self.request.graph.nodes[0].shape = TypeShape::Enum {
                identity: ConcreteTypeIdentity {
                    declaration: ty_symbol.clone(),
                    type_arguments: vec![],
                    const_arguments: vec![],
                    argument_order: vec![],
                },
                cases: vec![EnumCase {
                    name: "On".into(),
                    wire_name: "on".into(),
                    constructor_visibility: Visibility::Public,
                }],
            };
        }
        let name = &instance.roles[0].target.name;
        let header = b"type Value = boolean;\n";
        let ordinary = b"function makeValue(): Value { return false; }\n";
        let function = format!(
            "function {name}(c: CallContext, value: Value): Call<Value> {{ return completed(value); }}\n"
        );
        let file = &mut self.types.rendered.files[0];
        file.bytes = [header.as_slice(), ordinary.as_slice(), function.as_bytes()].concat();
        file.content = digest(&file.bytes);
        // The sibling helper is not an invented type operation/import. Its full
        // logical contract remains in request.helper_contracts for plan admission.
        self.types.api.requirements.clear();
        self.types.rendered.helper_requirements.clear();
        self.projection.helper_imports.clear();
    }
    #[allow(dead_code)] // The framed suite consumes the builder with its own channel context.
    pub fn with_inputs<T>(&self, run: impl FnOnce(&TargetBindingInputsV1<'_>) -> T) -> T {
        let artifact =
            target_type_resource_v1(&self.request, &self.types, &self.projection).unwrap();
        let admission = TargetResourceAdmissionV1 {
            expected_binding: self.projection.binding.clone(),
            resource: reference(&artifact),
            limits: self.request.limits.clone(),
        };
        let bundle = crate::baseline::Bundle(self.types.rendered.files.clone());
        let resource = read_target_type_resource_v1(&artifact.bytes, &admission, &bundle).unwrap();
        let instance = &self.plan.instances[0];
        let row = &self.plan.index[0];
        let leaves = vec![row.leaf.clone()];
        let category = if self.case {
            BindingBuiltinCategoryV1::Constructor
        } else {
            BindingBuiltinCategoryV1::Function
        };
        let builtins = [BindingBuiltinInputV1 {
            leaf: &row.leaf,
            source: &row.source,
            category,
            static_only: false,
            signature: Some(&instance.normalized_signature),
            semantics: &row.semantics,
            requirements: &row.requirements,
        }];
        let parameters = instance
            .normalized_signature
            .parameters
            .iter()
            .map(|p| TargetParameterV1 {
                r#type: TargetTypeRefV1::Graph(TypeId(17)),
                ownership: p.ownership,
            })
            .collect::<Vec<_>>();
        let result = TargetTypeRefV1::Graph(TypeId(17));
        let operations = [BindingOperationInputV1 {
            leaf: &instance.leaf,
            key: &instance.key,
            signature: &instance.normalized_signature,
            visibility: instance.visibility,
            parameters: &parameters,
            result: &result,
            control: None,
            requirements: &[],
            runtime_required: false,
            accepts_callable: false,
        }];
        let declarations = [BindingDeclarationInputV1 {
            declaration: &self.source_symbol,
            formal_order: &[],
            type_arguments: &[],
            length_arguments: &[],
            profile_arguments: &[],
            intrinsic_effects: None,
            self_type: None,
        }];
        let types = [BindingTypeInputV1 {
            source: &self.source_type,
            target: &result,
        }];
        let DeclType::Named { symbol, .. } = &self.source_type else {
            unreachable!()
        };
        let scalars = if self.case {
            vec![]
        } else {
            vec![BindingScalarInputV1 {
                kind: ScalarKind::Bool,
                declaration: symbol,
            }]
        };
        let actual = EmittedSymbol {
            module: instance.roles[0].target.module.clone(),
            name: instance.roles[0].target.name.clone(),
            artifact: self.types.rendered.files[0].path.clone(),
        };
        let declaration_start =
            b"type Value = boolean;\nfunction makeValue(): Value { return false; }\n".len() as u64;
        let emitted = [BindingArtifactInputV1 {
            package: &instance.roles[0].target.package,
            declaration: BindingArtifactDeclarationV1::Role(&instance.roles[0]),
            symbol: &actual,
            declaration_start,
            declaration_end: self.types.rendered.files[0].bytes.len() as u64,
            origin: OriginId(1),
        }];
        let array = crate::fixture::symbol("Array", DeclarationKind::BuiltinType);
        let result_symbol = crate::fixture::symbol("Result", DeclarationKind::Union);
        let size_error = crate::fixture::symbol("SizeError", DeclarationKind::Enum);
        let resource_artifact = reference(&artifact);
        run(&TargetBindingInputsV1 {
            contract: &self.plan.contract,
            binding: &self.plan.binding,
            library: &self.plan.library,
            bundle_content: &self.plan.bundle_content,
            builtins: &builtins,
            constructors: &[],
            native_events: &[],
            index: &self.plan.index,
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
            package: &self.package,
            helpers: &self.request.helper_contracts,
            finite_helpers: &[],
            resource: &resource,
            resource_artifact: &resource_artifact,
            artifacts: &bundle,
            declarations_in_artifacts: &emitted,
            occupied: &[],
        })
    }
}
fn package_source() -> PackageInstanceId {
    crate::fixture::package()
}
pub fn reference(file: &ArtifactFile) -> ArtifactRefV1 {
    ArtifactRefV1 {
        path: file.path.clone(),
        kind: file.kind,
        media_type: file.media_type.clone(),
        bytes: file.bytes.len() as u64,
        content: file.content.clone(),
        origin_ids: file.origin_ids.clone(),
    }
}
