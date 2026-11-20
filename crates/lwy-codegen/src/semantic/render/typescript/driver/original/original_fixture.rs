//! Nonempty neutral inputs are metadata only; every output comes from the original caller.
mod plan;
mod declarations;
use crate::semantic::render::typescript::support::test_support::*;
use crate::semantic::{
    graph::*, render_control::*, request::*, target_binding_plan::*, target_resource::*,
    target_types::*, validate::*,
};
struct Empty;
impl TargetArtifactBytesV1 for Empty {
    fn get(&self, _: &str) -> Option<&[u8]> {
        None
    }
}

fn symbol(name: &str, kind: DeclarationKind) -> RenderSymbolId {
    RenderSymbolId {
        declaration_path: vec![name.into()],
        kind,
        ..frame()
    }
}

#[derive(Clone, Copy)]
pub(in crate::semantic::render::typescript::driver) enum Placement {
    SameModule,
    SeparateModule,
}

pub(in crate::semantic::render::typescript::driver) fn fixture(
    placement: Placement,
    run: impl FnOnce(
        &TypeEmissionRequest,
        &TargetBoundRenderOptionsV1<'_>,
        &SourceTargetRenderOptionsV1<'_>,
        &RenderValidationContext,
        &mut SourceTargetWorkV1<'_, '_>,
    ),
) {
    let boolean = symbol("Bool", DeclarationKind::BuiltinType);
    let unit = symbol("Unit", DeclarationKind::BuiltinType);
    let array = symbol("Array", DeclarationKind::BuiltinType);
    let result = symbol("Result", DeclarationKind::Union);
    let size_error = symbol("SizeError", DeclarationKind::Enum);
    let mut function = symbol("identity", DeclarationKind::Function);
    let target_module = match placement {
        Placement::SameModule => vec!["types".into()],
        Placement::SeparateModule => {
            function.module.path = vec!["operations".into()];
            vec!["operations".into()]
        }
    };
    let logical = DeclType::Named {
        symbol: boolean.clone(),
        args: vec![],
    };
    let logical_unit = DeclType::Named {
        symbol: unit.clone(),
        args: vec![],
    };
    let signature = DeclSignature {
        parameters: vec![ParameterDecl {
            name: "value".into(),
            ty: logical.clone(),
            ownership: Ownership::Value,
        }],
        returns: logical.clone(),
        ..signature()
    };
    let mut request = crate::semantic::render::typescript::text::tests::request();
    request.limits.steps = 100_000_000;
    request.limits.artifact_bytes = 2_000_000;
    request.limits.artifact_files = 20;
    request.graph.nodes = vec![
        TypeNode {
            id: TypeId(17),
            origin: OriginId(1),
            derives: vec![Derive {
                protocol: "Eq".into(),
                codec_profile: None,
            }],
            shape: TypeShape::Scalar(ScalarKind::Bool),
        },
        TypeNode {
            id: TypeId(18),
            origin: OriginId(1),
            derives: vec![],
            shape: TypeShape::Scalar(ScalarKind::Unit),
        },
    ];
    request.graph.roots = vec![TypeId(17), TypeId(18)];
    request.origins.entries.push(OriginEntry {
        id: OriginId(1),
        source: None,
        parents: vec![],
        transform: OriginTransform::Synthetic,
        symbol: None,
        instance: None,
        helper: None,
    });
    request.module_names = vec![ModuleName {
        module: boolean.module.clone(),
        target: vec!["types".into()],
    }];
    if matches!(placement, Placement::SeparateModule) {
        request.module_names.push(ModuleName {
            module: function.module.clone(),
            target: target_module.clone(),
        });
    }
    request.helper_contracts.push(HelperContract {
        id: "fixture-helper".into(),
        revision: revision("fixture-helper"),
        public_entry: package().public_entry,
        symbols: vec![HelperSymbol {
            id: "operation".into(),
            signature: signature.clone(),
            abi: None,
        }],
        algorithm_revision: request.graph.semantics.clone(),
        data_revisions: vec![],
        catalogue_leaves: vec!["fixture/identity".into()],
        transitive: vec![],
    });
    let control = SourceRenderControlV1 {
        probe: &Continue,
        max_work_between_polls: 1,
    };
    with_assembly(&request, &control, |base, validation, producer| {
        let mut structural = base.structural.clone();
        structural.package.symbol_limit = 10_000;
        structural.package.module_roots = vec![TargetModuleRootV1 {
            module: boolean.module.clone(),
            path: "types.d.ts".into(),
        }];
        if matches!(placement, Placement::SeparateModule) {
            structural.package.module_roots.push(TargetModuleRootV1 {
                module: function.module.clone(),
                path: "operations.d.ts".into(),
            });
        }
        structural.package.dependencies = [
            "@learnwy/app-core/runtime",
            "@learnwy/app-core/values",
            "@learnwy/app-core/std",
        ]
        .into_iter()
        .map(|entry| NativePackageRef {
            identity: "@learnwy/app-core".into(),
            version: "0.1.0".into(),
            content: Digest(
                "d8a2a1e361b678a6ea383d099915f78cf85150f8e05da2a4d212cc85f9a73f9b".into(),
            ),
            public_entry: entry.into(),
            ..package()
        })
        .collect();
        // Producer naming is outside the rendering attempt. The with-work
        // caller below starts with the exact final options.control object.
        let (plan, row, key) = plan::plan(
            &request,
            &structural.package,
            base.binding,
            &function,
            &signature,
            &target_module,
            producer,
        );
        structural
            .bindings
            .push(plan.instances[0].selection.clone());
        let resource = declarations::resource(
            &boolean,
            &unit,
            &array,
            &result,
            &size_error,
            &function,
            &signature,
        );
        let reference = TargetTypeRefV1::Graph(TypeId(17));
        let unit_reference = TargetTypeRefV1::Graph(TypeId(18));
        let parameters = [TargetParameterV1 {
            r#type: reference.clone(),
            ownership: Ownership::Value,
        }];
        let operations = [BindingOperationInputV1 {
            leaf: &row.leaf,
            key: &key,
            signature: &signature,
            visibility: TargetVisibilityV1::Public,
            parameters: &parameters,
            result: &reference,
            control: None,
            requirements: &[],
            runtime_required: false,
            accepts_callable: false,
        }];
        let types = [
            BindingTypeInputV1 {
                source: &logical,
                target: &reference,
            },
            BindingTypeInputV1 {
                source: &logical_unit,
                target: &unit_reference,
            },
        ];
        let scalars = [
            BindingScalarInputV1 {
                kind: ScalarKind::Bool,
                declaration: &boolean,
            },
            BindingScalarInputV1 {
                kind: ScalarKind::Unit,
                declaration: &unit,
            },
        ];
        let builtins = [BindingBuiltinInputV1 {
            leaf: &row.leaf,
            source: &row.source,
            category: BindingBuiltinCategoryV1::Function,
            static_only: false,
            signature: Some(&signature),
            semantics: &row.semantics,
            requirements: &row.requirements,
        }];
        let declarations = [BindingDeclarationInputV1 {
            declaration: &function,
            formal_order: &[],
            type_arguments: &[],
            length_arguments: &[],
            profile_arguments: &[],
            intrinsic_effects: None,
            self_type: None,
        }];
        let leaves = [row.leaf.clone()];
        let index = [row.clone()];
        let facts = TargetBindingPreInputsV1 {
            contract: &plan.contract,
            binding: base.binding,
            library: &function.module.package,
            bundle_content: &plan.bundle_content,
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
            result: &result,
            size_error: &size_error,
            name_limits: BindingNameLimitsV1 {
                token: 10_000,
                qualified: 100_000,
                path: 10_000,
            },
            package: &structural.package,
            helpers: &request.helper_contracts,
            finite_helpers: &[],
            occupied: &[],
            dependency_artifacts: &Empty,
        };
        let source = SourceTargetRenderOptionsV1 {
            internal_hasher: None,
            structural: &structural,
            binding: base.binding,
            resource_inputs: &resource,
            control: SourceRenderControlV1 {
                probe: &Continue,
                max_work_between_polls: 1,
            },
        };
        let options = TargetBoundRenderOptionsV1 {
            internal_hasher: None,
            structural: &structural,
            binding: base.binding,
            resource_inputs: &resource,
            binding_input: TargetBindingRenderInputV1 {
                plan: &plan,
                facts: &facts,
                artifact_path: "binding.json",
            },
        };
        let mut owner = SourceTargetWorkV1::new(&request, &source.control, None).unwrap();
        run(&request, &options, &source, validation, &mut owner);
    });
}
