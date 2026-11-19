#![allow(dead_code)]

pub mod frame;
pub mod plan;
pub mod syntax;

use lwy_codegen::semantic::{graph::*, request::*, target_binding_plan::*, target_types::*};
use sha2::{Digest as _, Sha256};
pub fn digest(bytes: &[u8]) -> Digest {
    Digest(format!("{:x}", Sha256::digest(bytes)))
}
pub fn revision(name: &str) -> Revision {
    Revision {
        component: name.into(),
        major: 1,
        minor: 0,
        patch: 0,
        content: digest(name.as_bytes()),
    }
}
pub fn package() -> PackageInstanceId {
    PackageInstanceId {
        name: "synthetic.binding".into(),
        version: SemVersion {
            major: 1,
            minor: 0,
            patch: 0,
            prerelease: None,
            build: None,
        },
        source: digest(b"synthetic binding sources"),
    }
}
pub fn symbol(name: &str, kind: DeclarationKind) -> RenderSymbolId {
    RenderSymbolId {
        module: ModuleId {
            package: package(),
            path: vec!["fixture".into()],
        },
        declaration_path: vec![name.into()],
        kind,
        occurrence: None,
    }
}
pub fn ty(name: &str) -> DeclType {
    DeclType::Named {
        symbol: symbol(name, DeclarationKind::BuiltinType),
        args: vec![],
    }
}
pub fn signature() -> DeclSignature {
    DeclSignature {
        type_parameters: vec![],
        const_parameters: vec![],
        codec_profile_parameters: vec![],
        parameters: vec![
            ParameterDecl {
                name: "left".into(),
                ty: ty("Int32"),
                ownership: Ownership::Value,
            },
            ParameterDecl {
                name: "right".into(),
                ty: ty("Int32"),
                ownership: Ownership::Value,
            },
        ],
        returns: ty("Int32"),
        return_ownership: ReturnOwnership::Value,
        call_mode: DeclCallMode::Sync,
        effects: vec![],
    }
}
pub fn key() -> ConcreteBindingKeyV1 {
    ConcreteBindingKeyV1 {
        operation: OperationIdentityV1::Declaration(symbol("operation", DeclarationKind::Function)),
        arguments: vec![],
        signature: signature(),
        finite_call: FiniteCallV1::Ordinary,
    }
}
pub fn target_package() -> TargetPackagePlanV1 {
    TargetPackagePlanV1 {
        profile: ProfileId {
            id: "synthetic-profile".into(),
            revision: revision("profile"),
        },
        package: NativePackageRef {
            ecosystem: PackageEcosystemV1::Npm,
            identity: "synthetic-binding".into(),
            version: "1.0.0".into(),
            content: digest(b"pre-existing synthetic interface"),
            public_entry: "synthetic-binding/operations".into(),
        },
        module_roots: vec![],
        dependencies: vec![],
        symbol_limit: 100_000,
    }
}
pub fn body(semantics: Revision) -> FiniteHelperBodyV1 {
    let contract = revision("lwy.app.target-binding");
    let mut key = key();
    key.operation = OperationIdentityV1::SyntaxFinite {
        basis: SyntaxBasisV1 {
            library: package(),
            source: SyntaxSourceRefV1::Syntax {
                production: "ArrayExpr".into(),
            },
            semantics: semantics.clone(),
            grammar: SourceResourceRefV1 {
                path: "contracts/grammar-interface-freeze.md".into(),
                content: digest(b"synthetic grammar"),
            },
            intrinsic_rules: None,
            projection: contract.clone(),
        },
        rule: SyntaxRuleV1::ArrayConstruct,
    };
    key.arguments = vec![DeclArgument::Type(ty("Int32")), DeclArgument::Length(2)];
    key.finite_call = FiniteCallV1::ArrayConstruct;
    key.signature.parameters[0].name = "p0".into();
    key.signature.parameters[1].name = "p1".into();
    key.signature.returns = DeclType::Named {
        symbol: symbol("Array", DeclarationKind::BuiltinType),
        args: key.arguments.clone(),
    };
    FiniteHelperBodyV1 {
        schema: "lwy.finite-syntax-helper".into(),
        major: 1,
        minor: 0,
        contract,
        leaf: "A/new".into(),
        key: key.clone(),
        public_entry: target_package().package.public_entry,
        signature: key.signature,
        algorithm_revision: semantics,
        data_revisions: vec![],
        transitive: vec![],
    }
}
pub fn dependency() -> HelperContract {
    HelperContract {
        id: "synthetic.lifecycle".into(),
        revision: revision("synthetic.lifecycle"),
        public_entry: "synthetic-binding/values".into(),
        symbols: vec![HelperSymbol {
            id: "retain".into(),
            signature: signature(),
            abi: None,
        }],
        algorithm_revision: revision("synthetic.lifecycle.algorithm"),
        data_revisions: vec![],
        catalogue_leaves: vec!["synthetic/lifecycle".into()],
        transitive: vec![],
    }
}
pub fn requirement(contract: &HelperContract) -> HelperRequirement {
    HelperRequirement {
        contract_id: contract.id.clone(),
        revision: contract.revision.clone(),
        symbols: vec!["retain".into()],
    }
}
pub struct Probe(
    pub std::cell::Cell<lwy_codegen::semantic::render_control::RenderControlStateV1>,
    pub std::cell::Cell<u64>,
);
impl lwy_codegen::semantic::render_control::RenderControlProbeV1 for Probe {
    fn poll(&self) -> lwy_codegen::semantic::render_control::RenderControlStateV1 {
        self.1.set(self.1.get() + 1);
        self.0.get()
    }
}

use lwy_codegen::semantic::{render_control::*, target_resource::*, validate::*};
pub fn preparation_facts<'a>(input: &TargetBindingInputsV1<'a>) -> TargetBindingPreInputsV1<'a> {
    TargetBindingPreInputsV1 {
        contract: input.contract,
        binding: input.binding,
        library: input.library,
        bundle_content: input.bundle_content,
        builtins: input.builtins,
        constructors: input.constructors,
        native_events: input.native_events,
        index: input.index,
        catalogue_leaves: input.catalogue_leaves,
        grammar_leaves: input.grammar_leaves,
        resources: input.resources,
        operations: input.operations,
        declarations: input.declarations,
        types: input.types,
        scalars: input.scalars,
        array: input.array,
        result: input.result,
        size_error: input.size_error,
        name_limits: input.name_limits,
        package: input.package,
        helpers: input.helpers,
        finite_helpers: input.finite_helpers,
        occupied: input.occupied,
        dependency_artifacts: input.artifacts,
    }
}

pub fn assert_prepared(
    request: &TypeEmissionRequest,
    plan: &TargetBindingPlanV1,
    input: &TargetBindingInputsV1<'_>,
    projection: &TargetResourceProjectionV1,
) {
    let facts = preparation_facts(input);
    let structural = TargetRenderOptionsV1 {
        package: input.package.clone(),
        bindings: plan.instances.iter().map(|i| i.selection.clone()).collect(),
        opaque: vec![],
        layouts: projection.layouts.clone(),
    };
    let resources = TargetResourceInputsV1 {
        declarations: projection.declarations.clone(),
        support_types: vec![],
    };
    let validation = RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    let context = TargetBindingPreContextV1 {
        internal_hasher: None,
        request,
        structural: &structural,
        binding: input.binding,
        resource_inputs: &resources,
        validation: &validation,
        facts: &facts,
        artifact_path: "binding.json",
    };
    let probe = Probe(
        std::cell::Cell::new(RenderControlStateV1::Continue),
        std::cell::Cell::new(0),
    );
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    let mut owner = SourceTargetWorkV1::new(request, &control, None).unwrap();
    let prepared = prepare_target_binding_plan_with_work_v1(plan, &context, &mut owner).unwrap();
    assert_eq!(
        prepared
            .read_with_work(&mut owner)
            .unwrap()
            .plan
            .instances
            .len(),
        plan.instances.len()
    );
    for helper in prepared.read_with_work(&mut owner).unwrap().finite_helpers {
        assert!(helper.artifact().bytes.len() > 0);
    }
    let mut wrong = plan.clone();
    wrong.instances[0].roles.clear();
    assert!(prepare_target_binding_plan_with_work_v1(&wrong, &context, &mut owner).is_err());
}
