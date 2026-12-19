use super::*;
use crate::semantic::target_binding_plan::bound_output_checks as base;
mod ready;
mod hash;

pub(in crate::semantic::target_binding_plan) fn digest(bytes: &[u8]) -> Digest {
    use sha2::{Digest as _, Sha256};
    Digest(format!("{:x}", Sha256::digest(bytes)))
}
pub(in crate::semantic::target_binding_plan) fn revision(name: &str) -> Revision {
    Revision {
        component: name.into(),
        major: 1,
        minor: 0,
        patch: 0,
        content: digest(name.as_bytes()),
    }
}
fn native_package(name: &str) -> NativePackageRef {
    NativePackageRef {
        ecosystem: PackageEcosystemV1::Npm,
        identity: name.into(),
        version: "1.0.0".into(),
        content: digest(name.as_bytes()),
        public_entry: name.into(),
    }
}
fn emitted(name: &str) -> EmittedSymbol {
    EmittedSymbol {
        module: vec!["fixture".into()],
        name: name.into(),
        artifact: "factory.ts".into(),
    }
}
fn target(package: &NativePackageRef, name: &str) -> TargetSymbol {
    TargetSymbol {
        package: package.clone(),
        module: vec!["fixture".into()],
        name: name.into(),
        kind: TargetSymbolKindV1::Function,
    }
}
fn signature() -> ConcreteTargetSignatureV1 {
    ConcreteTargetSignatureV1 {
        context: TargetContextV1::Call,
        parameters: vec![],
        returns: TargetTypeRefV1::Graph(TypeId(17)),
        return_ownership: ReturnOwnership::Value,
        convention: TargetConventionV1::Leaf,
    }
}

pub(in crate::semantic::target_binding_plan) struct Fixture {
    request: TypeEmissionRequest,
    types: TargetTypesV1,
    projection: TargetResourceProjectionV1,
    package: TargetPackagePlanV1,
    plan: TargetBindingPlanV1,
    factory: GeneratedBodyDeclarationV1,
    implementation: GeneratedBodyDeclarationV1,
    expected_factory: TargetSymbol,
    expected_implementation: TargetSymbol,
    expected_signature: ConcreteTargetSignatureV1,
    wrapper: TargetHelperBindingV1,
    helper: TargetHelperBindingV1,
    representation: TargetHelperBindingV1,
    contracts: Vec<HelperContract>,
    body_contract: Revision,
    representation_revision: Revision,
}
impl Fixture {
    pub(in crate::semantic::target_binding_plan) fn new() -> Self {
        let mut request = base::request();
        request.dialect = Dialect::TypeScript;
        request.limits.steps = 100_000_000;
        request.graph.nodes = vec![TypeNode {
            id: TypeId(17),
            origin: OriginId(1),
            shape: TypeShape::Scalar(ScalarKind::Bool),
            derives: vec![],
        }];
        request.graph.roots = vec![TypeId(17)];
        request.origins.entries = vec![OriginEntry {
            id: OriginId(1),
            source: Some(SourceOrigin {
                file: FileId {
                    package: base::symbol("Bool").module.package,
                    path: "fixture.lwy".into(),
                },
                revision: SourceRevision {
                    content: digest(b"false"),
                    host_sequence: 1,
                    editor_version: None,
                },
                range: ByteRange { start: 0, end: 5 },
            }),
            parents: vec![],
            transform: OriginTransform::Source,
            symbol: None,
            instance: None,
            helper: None,
        }];
        let binding = TargetRequestBindingV1 {
            request: RequestInstanceV1 {
                authority: "synthetic".into(),
                instance: "00112233445566778899aabbccddeeff".into(),
                generation: 1,
            },
            compiler: revision("compiler"),
            design_contract: revision("design"),
            projection_contract: revision("projection"),
            semantics: request.graph.semantics.clone(),
            profile: revision("profile"),
            inputs: vec![],
        };
        let package = TargetPackagePlanV1 {
            profile: ProfileId {
                id: "synthetic-body-profile".into(),
                revision: binding.profile.clone(),
            },
            package: native_package("synthetic-output"),
            module_roots: vec![],
            dependencies: vec![native_package("synthetic-app")],
            symbol_limit: 100_000,
        };
        let declaration = b"type Bool = boolean; // \xe9\x9b\xaa\n";
        let prefix=b"export function createModule(binder: { boolMake(c: object): {kind: 'done', value: boolean}; wrapMake(body: (c: object) => {kind: 'done', value: boolean}): {compiler: (c: object) => {kind: 'done', value: boolean}} }) {\n";
        let implementation=b"function makeBool(c: object): { kind: 'done', value: boolean } { return binder.boolMake(c); }\n";
        let factory = b"return { entries: { makeBool: binder.wrapMake(makeBool) } };\n}\n";
        let bytes = [
            declaration.as_slice(),
            prefix.as_slice(),
            implementation.as_slice(),
            factory.as_slice(),
        ]
        .concat();
        let content = digest(&bytes);
        let mut origins = request.origins.clone();
        origins.mappings = vec![GeneratedMapping {
            artifact: "factory.ts".into(),
            artifact_content: content.clone(),
            generated: ByteRange {
                start: 0,
                end: bytes.len() as u64,
            },
            origins: vec![OriginId(1)],
            role: MappingRole::GeneratedGlue,
        }];
        let types = TargetTypesV1 {
            rendered: RenderedTypes {
                files: vec![ArtifactFile {
                    path: "factory.ts".into(),
                    kind: ArtifactKind::TargetSource,
                    media_type: "text/typescript".into(),
                    bytes,
                    content,
                    origin_ids: vec![OriginId(1)],
                }],
                symbols: vec![TypeSymbol {
                    key: SymbolKey {
                        ty: TypeId(17),
                        role: SymbolRole::Type,
                        member: None,
                    },
                    target: emitted("Bool"),
                }],
                alias_symbols: vec![],
                helper_requirements: vec![],
                origins,
            },
            api: TargetTypeApiV1 {
                schema: "lwy.target-type-api".into(),
                major: 1,
                minor: 0,
                dialect: Dialect::TypeScript,
                operations: vec![TypeOperationV1 {
                    type_id: TypeId(17),
                    role: ValueOperationRoleV1::Make,
                    member: None,
                    target: emitted("makeBool"),
                    signature: signature(),
                    visibility: TargetVisibilityV1::Public,
                    ownership: vec![],
                    return_ownership: ReturnOwnership::Value,
                }],
                frames: vec![],
                requirements: vec![],
            },
        };
        let implementation_start = (declaration.len() + prefix.len()) as u64;
        let implementation_end = implementation_start + implementation.len() as u64;
        let mut projection = TargetResourceProjectionV1 {
            binding: binding.clone(),
            declarations: vec![],
            definitions: vec![DefinitionV1 {
                id: DefinitionIdV1(0),
                body: DefinitionBodyV1::RequestNode {
                    type_id: TypeId(17),
                },
            }],
            type_map: vec![TypeMapEntryV1 {
                type_id: TypeId(17),
                definition: DefinitionIdV1(0),
            }],
            layouts: vec![],
            operation_links: vec![OperationLinkV1 {
                operation: 0,
                definition: DefinitionIdV1(0),
                codec_identity: None,
                symbol: 1,
            }],
            symbol_bindings: vec![
                SymbolBindingV1 {
                    target: emitted("Bool"),
                    declaration_start: 0,
                    declaration_end: declaration.len() as u64,
                    origin: OriginId(1),
                    helpers: vec![],
                },
                SymbolBindingV1 {
                    target: emitted("makeBool"),
                    declaration_start: implementation_start,
                    declaration_end: implementation_end,
                    origin: OriginId(1),
                    helpers: vec![],
                },
            ],
            helper_imports: vec![],
            codec_projections: vec![],
            range_bindings: vec![],
            range_companion: None,
        };
        let plan = TargetBindingPlanV1 {
            schema: "lwy.target-binding-plan".into(),
            major: 1,
            minor: 0,
            contract: revision("lwy.app.target-binding"),
            binding,
            library: base::symbol("Bool").module.package,
            bundle_content: digest(b"synthetic bundle"),
            index: vec![],
            instances: vec![],
        };
        let factory = GeneratedBodyDeclarationV1 {
            target: target(&package.package, "createModule"),
            emitted: emitted("createModule"),
            span: ByteRange {
                start: declaration.len() as u64,
                end: types.rendered.files[0].bytes.len() as u64,
            },
            origin: OriginId(1),
            visibility: TargetVisibilityV1::Public,
            kind: GeneratedBodyDeclarationKindV1::FactoryExport,
        };
        let implementation = GeneratedBodyDeclarationV1 {
            target: target(&package.package, "makeBool"),
            emitted: emitted("makeBool"),
            span: ByteRange {
                start: implementation_start,
                end: implementation_end,
            },
            origin: OriginId(1),
            visibility: TargetVisibilityV1::CompilerPrivate,
            kind: GeneratedBodyDeclarationKindV1::Implementation,
        };
        let mut contracts = Vec::new();
        let mut adapter = |name: &str| {
            let signature = DeclSignature {
                type_parameters: vec![],
                const_parameters: vec![],
                codec_profile_parameters: vec![],
                parameters: vec![],
                returns: DeclType::Named {
                    symbol: base::symbol("Bool"),
                    args: vec![],
                },
                return_ownership: ReturnOwnership::Value,
                call_mode: DeclCallMode::Sync,
                effects: vec![],
            };
            let contract = HelperContract {
                id: name.into(),
                revision: revision(name),
                public_entry: "synthetic-app".into(),
                symbols: vec![HelperSymbol {
                    id: name.into(),
                    signature: signature.clone(),
                    abi: None,
                }],
                algorithm_revision: revision("algorithm"),
                data_revisions: vec![],
                catalogue_leaves: vec!["synthetic/body".into()],
                transitive: vec![],
            };
            let binding = TargetHelperBindingV1 {
                requirement: HelperRequirement {
                    contract_id: name.into(),
                    revision: contract.revision.clone(),
                    symbols: vec![name.into()],
                },
                symbol_id: name.into(),
                declaration: signature,
                target: target(&package.dependencies[0], name),
                abi: BoundaryAbi::LanguageModule {
                    contract: revision("adapter-contract"),
                },
                convention: TargetConventionV1::Leaf,
                contract: revision("adapter-contract"),
            };
            contracts.push(contract);
            binding
        };
        let wrapper = adapter("wrapMake");
        let helper = adapter("boolMake");
        let representation = adapter("boolRepresentation");
        drop(adapter);
        request.helper_contracts = contracts.clone();
        projection.declarations = vec![DeclarationBindingV1 {
            symbol: base::symbol("Bool"),
            origin: OriginId(1),
            body: DeclarationBodyV1::Type {
                type_parameters: vec![],
                const_parameters: vec![],
                codec_profile_parameters: vec![],
            },
        }];
        Self {
            request,
            types,
            projection,
            plan,
            expected_factory: target(&package.package, "createModule"),
            expected_implementation: target(&package.package, "makeBool"),
            expected_signature: signature(),
            package,
            factory,
            implementation,
            wrapper,
            helper,
            representation,
            contracts,
            body_contract: revision("generated-body-links"),
            representation_revision: revision("bool-representation"),
        }
    }
    pub(in crate::semantic::target_binding_plan) fn with_ready<T>(
        &self,
        probe: &dyn RenderControlProbeV1,
        interval: u32,
        run: impl FnOnce(
            PreparedTargetBindingV1<'_>,
            PreparedTargetTypesV1,
            GeneratedBodyAdmissionV1<'_>,
            &mut SourceTargetWorkV1<'_, '_>,
        ) -> T,
    ) -> T {
        ready::run(self, probe, interval, run)
    }
}
