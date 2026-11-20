//! Real ordinary package/resource staging; synthetic H metadata supplies no Source program.
use crate::semantic::render::typescript::support::test_support::*;
use super::*;
use crate::semantic::{
    graph::*, render_control::*, request::*, symbol::*, target_resource::*, target_types::*,
};

#[test]
fn nonempty_unit_package_admits_actual_symbols_spans_and_original_work() {
    stage_unit(OperationModule::WithType);
}
#[test]
fn operation_only_module_resolves_real_graph_types_and_final_symbol_links() {
    stage_unit(OperationModule::Separate);
}
#[test]
fn library_result_keeps_its_supplied_reference_and_real_support_module() {
    stage_unit(OperationModule::LibraryResult);
}
#[derive(Clone, Copy)]
enum OperationModule {
    WithType,
    Separate,
    LibraryResult,
}
fn stage_unit(location: OperationModule) {
    let mut request = super::super::super::super::text::tests::request();
    request.limits.steps = 100_000_000;
    request.limits.artifact_bytes = 2_000_000;
    request.limits.artifact_files = 12;
    request.origins.entries.push(OriginEntry {
        id: OriginId(1),
        source: None,
        parents: vec![],
        transform: OriginTransform::Synthetic,
        symbol: None,
        instance: None,
        helper: None,
    });
    request.graph.nodes.push(TypeNode {
        id: TypeId(1),
        origin: OriginId(1),
        derives: vec![],
        shape: TypeShape::Scalar(ScalarKind::Unit),
    });
    request.graph.roots.push(TypeId(1));
    let source_module = frame().module;
    request.module_names.push(ModuleName {
        module: source_module.clone(),
        target: vec!["unitTypes".into()],
    });
    let mut operation_module = source_module.clone();
    operation_module.path = vec!["unit_operations".into()];
    let (target_module, target_path, packet) = match location {
        OperationModule::WithType => (vec!["unitTypes".into()], "unit/types.d.ts", "same"),
        OperationModule::Separate | OperationModule::LibraryResult => {
            request.module_names.push(ModuleName {
                module: operation_module.clone(),
                target: vec!["unitOps".into()],
            });
            (
                vec!["unitOps".into()],
                "unit/operations.d.ts",
                if matches!(location, OperationModule::LibraryResult) {
                    "library"
                } else {
                    "separate"
                },
            )
        }
    };
    let control = SourceRenderControlV1 {
        probe: &Continue,
        max_work_between_polls: 1,
    };
    with_assembly(&request, &control, |base, validation, owner| {
        let native = |entry: &str| NativePackageRef {
            identity: "@learnwy/app-core".into(),
            version: "0.1.0".into(),
            content: Digest(
                "d8a2a1e361b678a6ea383d099915f78cf85150f8e05da2a4d212cc85f9a73f9b".into(),
            ),
            public_entry: entry.into(),
            ..package()
        };
        let mut structural = base.structural.clone();
        structural.package.module_roots.push(TargetModuleRootV1 {
            module: source_module,
            path: "unit/types.d.ts".into(),
        });
        if matches!(
            location,
            OperationModule::Separate | OperationModule::LibraryResult
        ) {
            structural.package.module_roots.push(TargetModuleRootV1 {
                module: operation_module,
                path: target_path.into(),
            });
        }
        structural.package.dependencies = vec![
            native("@learnwy/app-core/runtime"),
            native("@learnwy/app-core/values"),
            native("@learnwy/app-core/std"),
        ];
        let mut declaration = frame();
        declaration.kind = DeclarationKind::BuiltinType;
        declaration.declaration_path = vec!["HUnitSupport".into()];
        let library = TargetTypeRefV1::Library {
            declaration: declaration.clone(),
            arguments: vec![],
        };
        let resources = TargetResourceInputsV1 {
            declarations: vec![DeclarationBindingV1 {
                symbol: declaration,
                origin: OriginId(1),
                body: DeclarationBodyV1::Type {
                    type_parameters: vec![],
                    const_parameters: vec![],
                    codec_profile_parameters: vec![],
                },
            }],
            support_types: vec![SupportTypeDefinitionV1 {
                reference: library.clone(),
                origin: OriginId(1),
                derives: vec![],
                shape: SupportTypeShapeV1::Scalar(ScalarKind::Unit),
            }],
        };
        let options = TargetTypeAssemblyOptionsV1 {
            internal_hasher: base.internal_hasher,
            structural: &structural,
            resource_inputs: if matches!(location, OperationModule::LibraryResult) {
                &resources
            } else {
                base.resource_inputs
            },
            ..*base
        };
        let api = TargetTypeApiV1 {
            schema: "lwy.target-type-api".into(),
            major: 1,
            minor: 0,
            dialect: Dialect::TypeScript,
            operations: vec![TypeOperationV1 {
                type_id: TypeId(1),
                role: ValueOperationRoleV1::Make,
                member: None,
                target: EmittedSymbol {
                    module: target_module,
                    name: "makeUnit".into(),
                    artifact: target_path.into(),
                },
                signature: ConcreteTargetSignatureV1 {
                    context: TargetContextV1::Call,
                    parameters: vec![],
                    returns: if matches!(location, OperationModule::LibraryResult) {
                        library.clone()
                    } else {
                        TargetTypeRefV1::Graph(TypeId(1))
                    },
                    return_ownership: ReturnOwnership::Value,
                    convention: TargetConventionV1::Leaf,
                },
                visibility: TargetVisibilityV1::Public,
                ownership: vec![],
                return_ownership: ReturnOwnership::Value,
            }],
            frames: vec![],
            requirements: vec![],
        };
        owner.unit().unwrap();
        let spent = owner.performed();
        let view =
            prepare_target_type_view_with_work_v1(&request, &options, validation, owner).unwrap();
        let mut draft = emit(&view, &options, &api, owner).unwrap();
        finish(&options, &mut draft, owner).unwrap();
        let (types, projection) = draft.parts();
        let prepared = prepare_target_types_with_work_v1(
            &request, types, projection, &options, validation, owner,
        )
        .unwrap();
        drop(draft);
        drop(view);
        owner.poll().unwrap();
        assert!(owner.performed() > spent);
        let actual = prepared.read_with_work(owner).unwrap();
        assert_eq!(actual.types.api.operations, api.operations);
        let resource = actual.resource.admitted_data();
        let operation = &resource.api.operations[0];
        let binding = resource
            .symbol_bindings
            .iter()
            .find(|binding| binding.target == operation.target)
            .unwrap();
        let file = actual
            .types
            .rendered
            .files
            .iter()
            .find(|file| file.path == binding.target.artifact)
            .unwrap();
        let expected = if matches!(location, OperationModule::LibraryResult) {
            "export declare function makeUnit(c:LwyContext):LwyCall<LSupport_S0>;\n"
        } else {
            "export declare function makeUnit(c:LwyContext):LwyCall<LType_S0>;\n"
        };
        assert_eq!(
            &file.bytes[binding.declaration_start as usize..binding.declaration_end as usize],
            expected.as_bytes()
        );
        let types = actual
            .types
            .rendered
            .files
            .iter()
            .find(|file| file.path == "unit/types.d.ts")
            .unwrap();
        assert!(
            std::str::from_utf8(&types.bytes)
                .unwrap()
                .contains("export type LType_S0=LwyValues.Unit;\n")
        );
        if matches!(
            location,
            OperationModule::Separate | OperationModule::LibraryResult
        ) {
            assert!(
                std::str::from_utf8(&file.bytes)
                    .unwrap()
                    .contains("from \"#lwy/unit/types.d.js\"")
            );
        }
        if matches!(location, OperationModule::LibraryResult) {
            assert_eq!(operation.signature.returns, library);
            assert!(
                std::str::from_utf8(&file.bytes)
                    .unwrap()
                    .contains("from \"#lwy/lwy-support.d.js\"")
            );
            let support = actual
                .types
                .rendered
                .files
                .iter()
                .find(|file| file.path == "lwy-support.d.ts")
                .unwrap();
            assert!(
                std::str::from_utf8(&support.bytes)
                    .unwrap()
                    .contains("export type LSupport_S0=LwySupportValues.Unit;\n")
            );
        }
        assert_eq!(file.content, owner.digest(&file.bytes).unwrap());
        assert!(
            actual
                .types
                .rendered
                .origins
                .mappings
                .iter()
                .any(|mapping| mapping.artifact == file.path
                    && mapping.artifact_content == file.content
                    && mapping.generated.start == binding.declaration_start
                    && mapping.generated.end == binding.declaration_end
                    && mapping.origins == [OriginId(1)])
        );
        assert!(
            actual
                .types
                .rendered
                .files
                .iter()
                .any(|file| file.path == actual.resource_artifact.path)
        );
        if let Some(directory) = std::env::var_os("LWY_TASK55_EMIT_ORDINARY_UNIT_PATH") {
            let directory = std::path::PathBuf::from(directory).join(packet);
            for file in &actual.types.rendered.files {
                let path = directory.join(&file.path);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, &file.bytes).unwrap();
            }
        }
    });
}
