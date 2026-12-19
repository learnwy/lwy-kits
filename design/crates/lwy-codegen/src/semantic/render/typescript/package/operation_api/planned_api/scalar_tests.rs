//! Ordinary scalar artifacts are consumed with the real public generated Boolean factory.
use super::*;
use crate::semantic::render::typescript::package::ordinary_routes::ordinary;
use crate::semantic::render::typescript::support::test_support::*;
use crate::semantic::{graph::*, render_control::*, request::*, target_resource::*};

#[test]
fn all_scalar_images_reach_real_package_symbols_without_a_second_brand() {
    use ScalarKind::*;
    let kinds = [
        Bool, Unit, Never, Int8, Int16, Int32, Int64, UInt8, UInt16, UInt32, UInt64, Float32,
        Float64, BigInt, Decimal, Scalar, String, Bytes, Regex, Duration, Json,
    ];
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
    for (index, kind) in kinds.into_iter().enumerate() {
        let id = TypeId(u32::try_from(index + 1).unwrap());
        request.graph.nodes.push(TypeNode {
            id,
            origin: OriginId(1),
            derives: vec![],
            shape: TypeShape::Scalar(kind),
        });
        request.graph.roots.push(id);
    }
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
        let view =
            prepare_target_type_view_with_work_v1(&request, &options, validation, owner).unwrap();
        let mut draft = ordinary::values(&view, &options, owner).unwrap();
        ordinary::finish(&options, &mut draft, owner).unwrap();
        let (types, projection) = draft.parts();
        let prepared = prepare_target_types_with_work_v1(
            &request, types, projection, &options, validation, owner,
        )
        .unwrap();
        drop(draft);
        drop(view);
        let actual = prepared.read_with_work(owner).unwrap();
        for node in &request.graph.nodes {
            let symbol = actual
                .types
                .rendered
                .symbols
                .iter()
                .find(|symbol| {
                    symbol.key.ty == node.id
                        && symbol.key.role == crate::semantic::symbol::SymbolRole::Type
                })
                .unwrap();
            let binding = actual.resource.symbol(&symbol.target).unwrap();
            assert_eq!(binding.origin, OriginId(1));
            assert!(binding.declaration_start < binding.declaration_end);
        }
        let declaration = actual
            .types
            .rendered
            .files
            .iter()
            .find(|file| file.path == "types.d.ts")
            .unwrap();
        let source = std::str::from_utf8(&declaration.bytes).unwrap();
        assert!(!source.contains("lwyTypeBrand"));
        assert!(!source.contains("boolean&"));
        assert_eq!(
            declaration.content,
            owner.digest(&declaration.bytes).unwrap()
        );
        if let Some(directory) = std::env::var_os("LWY_TASK55_EMIT_SCALAR_IMAGES_PATH") {
            let directory = std::path::PathBuf::from(directory);
            for file in &actual.types.rendered.files {
                let path = directory.join(&file.path);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, &file.bytes).unwrap();
            }
        }
    });
}
