//! The actual constructor API and emitted declaration are derived from checked source shapes.
use super::*;
use crate::semantic::render::typescript::package::ordinary_routes::ordinary;
use crate::semantic::render::typescript::support::test_support::*;
use crate::semantic::{graph::*, render_control::*, request::*, target_resource::*};

#[test]
fn graph_derived_unit_constructor_reaches_actual_shared_package_resource() {
    let mut request = super::super::super::super::text::tests::request();
    request.limits.steps = 100_000_000;
    request.limits.artifact_bytes = 2_000_000;
    request.limits.artifact_files = 12;
    request.graph.nodes.push(TypeNode {
        id: TypeId(71),
        origin: OriginId(1),
        derives: vec![],
        shape: TypeShape::Tuple(vec![]),
    });
    request.graph.roots.push(TypeId(71));
    request.origins.entries.push(OriginEntry {
        id: OriginId(1),
        source: None,
        parents: vec![],
        transform: OriginTransform::Synthetic,
        symbol: None,
        instance: None,
        helper: None,
    });
    let module = frame().module;
    request.module_names.push(ModuleName {
        module: module.clone(),
        target: vec!["types".into()],
    });
    let control = SourceRenderControlV1 {
        probe: &Continue,
        max_work_between_polls: 1,
    };
    with_assembly(&request, &control, |base, validation, owner| {
        let mut structural = base.structural.clone();
        structural.package.module_roots.push(TargetModuleRootV1 {
            module,
            path: "types.d.ts".into(),
        });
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
        let options = TargetTypeAssemblyOptionsV1 {
            internal_hasher: base.internal_hasher,
            structural: &structural,
            ..*base
        };
        owner.unit().unwrap();
        let spent = owner.performed();
        let view =
            prepare_target_type_view_with_work_v1(&request, &options, validation, owner).unwrap();
        // No literal expected operation signature is supplied to this path.
        let mut draft = ordinary::constructors(&view, &options, owner).unwrap();
        ordinary::finish(&options, &mut draft, owner).unwrap();
        let (types, projection) = draft.parts();
        let prepared = prepare_target_types_with_work_v1(
            &request, types, projection, &options, validation, owner,
        )
        .unwrap();
        drop(draft);
        drop(view);
        assert!(owner.performed() > spent);
        let actual = prepared.read_with_work(owner).unwrap();
        let operation = actual
            .types
            .api
            .operations
            .iter()
            .find(|operation| {
                operation.type_id == TypeId(71) && operation.role == ValueOperationRoleV1::Make
            })
            .unwrap();
        assert!(operation.signature.parameters.is_empty());
        assert_eq!(
            operation.signature.returns,
            TargetTypeRefV1::Graph(TypeId(71))
        );
        assert_eq!(operation.return_ownership, ReturnOwnership::Value);
        assert_eq!(operation.visibility, TargetVisibilityV1::Public);
        let resource = actual.resource.admitted_data();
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
            .find(|file| file.path == operation.target.artifact)
            .unwrap();
        assert_eq!(
            &file.bytes[binding.declaration_start as usize..binding.declaration_end as usize],
            b"export declare function lwyConstructor0(c:LwyContext):LwyCall<LType_S0>;\n"
        );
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
        if let Some(directory) = std::env::var_os("LWY_TASK55_EMIT_DERIVED_CONSTRUCTORS_PATH") {
            let directory = std::path::PathBuf::from(directory);
            for file in &actual.types.rendered.files {
                let path = directory.join(&file.path);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, &file.bytes).unwrap();
            }
        }
    });
}
