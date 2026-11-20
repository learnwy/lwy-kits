//! Real product API, package visibility and field provenance join at shared admission.
use crate::semantic::render::typescript::support::test_support::*;
use crate::semantic::render::typescript::package::ordinary_routes::ordinary;
use super::*;
use crate::semantic::{graph::*, render_control::*, request::*, target_resource::*};

#[test]
fn derived_product_members_keep_semantic_names_private_access_and_field_origins() {
    let mut request = super::super::super::super::text::tests::request();
    request.limits.steps = 100_000_000;
    request.limits.artifact_bytes = 2_000_000;
    request.limits.artifact_files = 12;
    let declaration = frame();
    request.graph.nodes = vec![
        TypeNode {
            id: TypeId(1),
            origin: OriginId(1),
            derives: vec![],
            shape: TypeShape::Scalar(ScalarKind::Bool),
        },
        TypeNode {
            id: TypeId(2),
            origin: OriginId(1),
            derives: vec![],
            shape: TypeShape::Record {
                identity: ConcreteTypeIdentity {
                    declaration: declaration.clone(),
                    type_arguments: vec![],
                    const_arguments: vec![],
                    argument_order: vec![],
                },
                fields: vec![
                    RenderedField {
                        name: "enabled".into(),
                        wire_name: "transportEnabled".into(),
                        ty: TypeId(1),
                        optional: true,
                        visibility: Visibility::Public,
                        origin: OriginId(2),
                    },
                    RenderedField {
                        name: "hidden".into(),
                        wire_name: "transportHidden".into(),
                        ty: TypeId(1),
                        optional: false,
                        visibility: Visibility::Private,
                        origin: OriginId(2),
                    },
                ],
            },
        },
        TypeNode {
            id: TypeId(9),
            origin: OriginId(1),
            derives: vec![],
            shape: TypeShape::Presence(TypeId(1)),
        },
    ];
    request.graph.roots.push(TypeId(2));
    for id in [OriginId(1), OriginId(2)] {
        request.origins.entries.push(OriginEntry {
            id,
            source: None,
            parents: vec![],
            transform: OriginTransform::Synthetic,
            symbol: None,
            instance: None,
            helper: None,
        });
    }
    request.module_names.push(ModuleName {
        module: declaration.module.clone(),
        target: vec!["types".into()],
    });
    let inputs = TargetResourceInputsV1 {
        declarations: vec![DeclarationBindingV1 {
            symbol: declaration.clone(),
            origin: OriginId(1),
            body: DeclarationBodyV1::Type {
                type_parameters: vec![],
                const_parameters: vec![],
                codec_profile_parameters: vec![],
            },
        }],
        support_types: vec![],
    };
    let control = SourceRenderControlV1 {
        probe: &Continue,
        max_work_between_polls: 1,
    };
    with_assembly(&request, &control, |base, validation, owner| {
        let mut structural = base.structural.clone();
        structural.package.module_roots.push(TargetModuleRootV1 {
            module: declaration.module.clone(),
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
            resource_inputs: &inputs,
            ..*base
        };
        let view =
            prepare_target_type_view_with_work_v1(&request, &options, validation, owner).unwrap();
        let mut draft = ordinary::products(&view, &options, owner).unwrap();
        ordinary::finish(&options, &mut draft, owner).unwrap();
        let (types, projection) = draft.parts();
        let prepared = prepare_target_types_with_work_v1(
            &request, types, projection, &options, validation, owner,
        )
        .unwrap();
        drop(draft);
        drop(view);
        let actual = prepared.read_with_work(owner).unwrap();
        let operations = &actual.types.api.operations;
        let make = operations
            .iter()
            .find(|operation| {
                operation.type_id == TypeId(2) && operation.role == ValueOperationRoleV1::Make
            })
            .unwrap();
        assert_eq!(make.visibility, TargetVisibilityV1::OwnerModule);
        for (field, reference, visibility) in [
            (
                "enabled",
                TargetTypeRefV1::Graph(TypeId(9)),
                TargetVisibilityV1::Public,
            ),
            (
                "hidden",
                TargetTypeRefV1::Graph(TypeId(1)),
                TargetVisibilityV1::OwnerModule,
            ),
        ] {
            for role in [ValueOperationRoleV1::Project, ValueOperationRoleV1::Update] {
                let operation = operations
                    .iter()
                    .find(|operation| {
                        operation.type_id == TypeId(2)
                            && operation.role == role
                            && operation.member.as_deref() == Some(field)
                    })
                    .unwrap();
                assert_eq!(operation.visibility, visibility);
                assert_eq!(
                    operation.signature.parameters[0],
                    TargetParameterV1 {
                        r#type: TargetTypeRefV1::Graph(TypeId(2)),
                        ownership: Ownership::Borrow
                    }
                );
                if role == ValueOperationRoleV1::Project {
                    assert_eq!(operation.signature.returns, reference);
                } else {
                    assert_eq!(operation.signature.parameters[1].r#type, reference);
                    assert_eq!(
                        operation.signature.returns,
                        TargetTypeRefV1::Graph(TypeId(2))
                    );
                }
                let binding = actual
                    .resource
                    .admitted_data()
                    .symbol_bindings
                    .iter()
                    .find(|binding| binding.target == operation.target)
                    .unwrap();
                assert_eq!(binding.origin, OriginId(2));
                let file = actual
                    .types
                    .rendered
                    .files
                    .iter()
                    .find(|file| file.path == binding.target.artifact)
                    .unwrap();
                assert_eq!(file.content, owner.digest(&file.bytes).unwrap());
                assert!(actual.types.rendered.origins.mappings.iter().any(
                    |mapping| mapping.artifact == file.path
                        && mapping.artifact_content == file.content
                        && mapping.generated.start == binding.declaration_start
                        && mapping.generated.end == binding.declaration_end
                        && mapping.origins == [OriginId(2)]
                ));
            }
        }
        assert!(
            operations
                .iter()
                .all(
                    |operation| operation.member.as_deref() != Some("transportEnabled")
                        && operation.member.as_deref() != Some("transportHidden")
                )
        );
        if let Some(directory) = std::env::var_os("LWY_TASK55_EMIT_DERIVED_PRODUCTS_PATH") {
            let directory = std::path::PathBuf::from(directory);
            for file in &actual.types.rendered.files {
                let path = directory.join(&file.path);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, &file.bytes).unwrap();
            }
        }
    });
}
