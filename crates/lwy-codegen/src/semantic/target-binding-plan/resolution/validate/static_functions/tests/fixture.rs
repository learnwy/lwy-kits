//! Synthetic independent source facts for the existing index/instance validators.
use super::*;
use crate::semantic::target_binding_plan::{bound_output_checks as base, semantic_inputs::Origins};
use crate::semantic::{target_resource::*, target_types::*};

pub(super) struct Fixture {
    pub request: TypeEmissionRequest,
    pub source: BuiltinSourceRef,
    pub signature: DeclSignature,
    pub category: BindingBuiltinCategoryV1,
    pub static_only: bool,
    pub expected: Vec<LeafDispositionV1>,
    pub headers: Vec<DeclarationBindingV1>,
    pub resources: Vec<SourceResourceRefV1>,
}
impl Fixture {
    pub fn new() -> Self {
        let mut request = base::request();
        let mut public = base::symbol("derive");
        public.kind = DeclarationKind::Method;
        public.declaration_path = vec!["Codec".into(), "derive".into()];
        public.occurrence = Some(85);
        let source = BuiltinSourceRef::Symbol(public.clone());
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
        // Actual P is deliberately richer than normalized raw metadata.
        let mut actual = signature.clone();
        actual.type_parameters.push(TypeParameterDecl {
            name: "T".into(),
            bounds: vec![],
        });
        actual.codec_profile_parameters.push("P".into());
        actual.returns = DeclType::Named {
            symbol: base::symbol("Codec"),
            args: vec![
                DeclArgument::Type(DeclType::Parameter(0)),
                DeclArgument::CodecProfileParameter(0),
            ],
        };
        request.origins.entries.push(OriginEntry {
            id: OriginId(1),
            source: Some(SourceOrigin {
                file: FileId {
                    package: public.module.package.clone(),
                    path: "fixture.lwy".into(),
                },
                revision: SourceRevision {
                    content: request.origins.snapshot.clone(),
                    host_sequence: 0,
                    editor_version: None,
                },
                range: ByteRange { start: 0, end: 1 },
            }),
            parents: vec![],
            transform: OriginTransform::Source,
            symbol: Some(public.clone()),
            instance: None,
            helper: None,
        });
        Self {
            expected: vec![LeafDispositionV1 {
                leaf: "C/derive".into(),
                source: source.clone(),
                semantics: request.graph.semantics.clone(),
                disposition: LeafDispositionKindV1::IdentityOnly(IdentityReasonV1::StaticRule),
                requirements: vec![],
                origin: OriginId(1),
            }],
            headers: vec![DeclarationBindingV1 {
                symbol: public,
                origin: OriginId(1),
                body: DeclarationBodyV1::Callable { signature: actual },
            }],
            request,
            source,
            signature,
            category: BindingBuiltinCategoryV1::Function,
            static_only: true,
            resources: vec![],
        }
    }
    pub fn with_inputs<T>(
        &self,
        run: impl FnOnce(&SemanticInputs<'_>, &mut Kernel<'_, '_>) -> Result<T, E>,
    ) -> Result<T, E> {
        let revision = &self.request.graph.semantics;
        let binding = TargetRequestBindingV1 {
            request: RequestInstanceV1 {
                authority: "synthetic".into(),
                instance: "0".repeat(32),
                generation: 1,
            },
            compiler: revision.clone(),
            design_contract: revision.clone(),
            projection_contract: revision.clone(),
            semantics: revision.clone(),
            profile: revision.clone(),
            inputs: vec![],
        };
        let symbol = base::symbol("Type");
        let package = TargetPackagePlanV1 {
            profile: ProfileId {
                id: "synthetic".into(),
                revision: revision.clone(),
            },
            package: NativePackageRef {
                ecosystem: PackageEcosystemV1::Npm,
                identity: "synthetic".into(),
                version: "1.0.0".into(),
                content: revision.content.clone(),
                public_entry: "synthetic".into(),
            },
            module_roots: vec![],
            dependencies: vec![],
            symbol_limit: 100,
        };
        struct NoArtifacts;
        impl TargetArtifactBytesV1 for NoArtifacts {
            fn get(&self, _: &str) -> Option<&[u8]> {
                None
            }
        }
        let leaves = vec!["C/derive".into()];
        let builtins = [BindingBuiltinInputV1 {
            leaf: "C/derive",
            source: &self.source,
            category: self.category,
            static_only: self.static_only,
            signature: Some(&self.signature),
            semantics: revision,
            requirements: &[],
        }];
        let inputs = SemanticInputs {
            facts: TargetBindingPreInputsV1 {
                contract: revision,
                binding: &binding,
                library: &symbol.module.package,
                bundle_content: &revision.content,
                builtins: &builtins,
                constructors: &[],
                native_events: &[],
                index: &self.expected,
                catalogue_leaves: &leaves,
                grammar_leaves: &leaves,
                resources: &self.resources,
                operations: &[],
                declarations: &[],
                types: &[],
                scalars: &[],
                array: &symbol,
                result: &symbol,
                size_error: &symbol,
                name_limits: BindingNameLimitsV1 {
                    token: 100,
                    qualified: 100,
                    path: 100,
                },
                package: &package,
                helpers: &[],
                finite_helpers: &[],
                occupied: &[],
                dependency_artifacts: &NoArtifacts,
            },
            view: Metadata {
                request: &self.request,
                declarations: &self.headers,
                definitions: &[],
                type_map: &[],
                layouts: &[],
                origins: Origins::new(&self.request.origins),
            },
            final_input: None,
        };
        crate::semantic::target_resource::with_independent_kernel(&self.request.limits, |k| {
            run(&inputs, k)
        })
    }
    pub fn check(&self, candidate: &[LeafDispositionV1]) -> Result<(), E> {
        self.with_inputs(|inputs, k| {
            let plan = TargetBindingPlanV1 {
                schema: "lwy.target-binding-plan".into(),
                major: 1,
                minor: 0,
                contract: inputs.contract.clone(),
                binding: inputs.binding.clone(),
                library: inputs.library.clone(),
                bundle_content: inputs.bundle_content.clone(),
                index: candidate.to_vec(),
                instances: vec![],
            };
            super::super::super::index(&plan, inputs, k, &Context::default())
        })
    }
    pub fn associated(&mut self) {
        let BuiltinSourceRef::Symbol(public) = &self.source else {
            unreachable!()
        };
        let mut intrinsic = public.clone();
        intrinsic.kind = DeclarationKind::Function;
        intrinsic.declaration_path = vec!["intrinsic_derive".into()];
        intrinsic.occurrence = Some(86);
        let mut origin = self.request.origins.entries[0].clone();
        origin.id = OriginId(2);
        origin.symbol = Some(intrinsic.clone());
        self.request.origins.entries.push(origin);
        let template = |declaration: RenderSymbolId, at, body_origin| BindingSourceTemplateV1 {
            definition: BindingSourceDefinitionV1 {
                declaration: declaration.clone(),
                declaration_origin: at,
                body_origin,
            },
            declaration,
            signature: self.signature.clone(),
            formal_order: vec![],
            type_arguments: vec![],
            length_arguments: vec![],
            profile_arguments: vec![],
            self_type: None,
            member: None,
            visibility: TargetVisibilityV1::OwnerModule,
        };
        let mut public_template = template(public.clone(), OriginId(1), Some(OriginId(1)));
        public_template.self_type = Some(DeclType::Tuple(vec![]));
        public_template.member = Some(BindingSourceMemberV1 {
            owner: base::symbol("Codec"),
            member: public.clone(),
        });
        let implementation = template(intrinsic.clone(), OriginId(2), None);
        let law = Revision {
            component: "lwy.app.target-declaration-association".into(),
            content: Digest(
                "9c640c3f7aea61476dbb4d9a6174b5961eb3ee34aa87d80006c0d9c99e9c0367".into(),
            ),
            ..self.expected[0].semantics.clone()
        };
        self.resources.push(SourceResourceRefV1 {
            path: "contracts/target-declaration-association-v1.md".into(),
            content: law.content.clone(),
        });
        let edge = BindingCheckedCallEdgeV1 {
            caller: public_template.definition.clone(),
            callee: intrinsic,
            call_origin: OriginId(1),
            callee_arguments: vec![],
            callee_signature: self.signature.clone(),
            member: None,
        };
        self.expected[0].disposition = LeafDispositionKindV1::AssociatedDeclarationTemplate {
            association_contract: law,
            public: public_template,
            finite: None,
            implementations: vec![BindingImplementationAssociationV1 {
                implementation,
                intrinsic_origin: OriginId(2),
                semantics: self.expected[0].semantics.clone(),
                requirements: vec![],
                paths: vec![vec![edge]],
            }],
        };
    }
}
