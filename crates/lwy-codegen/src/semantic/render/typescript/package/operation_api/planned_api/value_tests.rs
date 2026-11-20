//! Value lifecycle and private newtype operations use stable semantic target names.
use crate::semantic::render::typescript::support::test_support::*;
use crate::semantic::render::typescript::package::ordinary_routes::ordinary;
use super::*;
use crate::semantic::{graph::*, render_control::*, request::*, target_resource::*};

#[test]
fn newtype_lifecycle_package_keeps_private_getter_and_names_across_renumbering() {
    let mut prior = None;
    for (secret, unit, boolean, pair) in [
        (TypeId(4), TypeId(11), TypeId(1), TypeId(20)),
        (TypeId(2), TypeId(3), TypeId(19), TypeId(7)),
    ] {
        let mut request = super::super::super::super::text::tests::request();
        request.limits.steps = 100_000_000;
        request.limits.artifact_bytes = 2_000_000;
        request.limits.artifact_files = 12;
        let mut declaration = frame();
        declaration.kind = DeclarationKind::Newtype;
        declaration.declaration_path = vec!["Secret".into()];
        request.graph.nodes = vec![
            TypeNode {
                id: boolean,
                origin: OriginId(1),
                derives: vec![],
                shape: TypeShape::Scalar(ScalarKind::Bool),
            },
            TypeNode {
                id: secret,
                origin: OriginId(1),
                derives: vec![Derive {
                    protocol: "Eq".into(),
                    codec_profile: None,
                }],
                shape: TypeShape::Newtype {
                    identity: ConcreteTypeIdentity {
                        declaration: declaration.clone(),
                        type_arguments: vec![],
                        const_arguments: vec![],
                        argument_order: vec![],
                    },
                    underlying: boolean,
                },
            },
            TypeNode {
                id: unit,
                origin: OriginId(1),
                derives: vec![],
                shape: TypeShape::Tuple(vec![]),
            },
        ];
        request.graph.nodes.push(TypeNode {
            id: pair,
            origin: OriginId(1),
            derives: vec![],
            shape: TypeShape::Tuple(vec![boolean, boolean]),
        });
        request.graph.roots = vec![secret, unit, boolean, pair];
        request.origins.entries.push(OriginEntry {
            id: OriginId(1),
            source: None,
            parents: vec![],
            transform: OriginTransform::Synthetic,
            symbol: None,
            instance: None,
            helper: None,
        });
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
            let view = prepare_target_type_view_with_work_v1(&request, &options, validation, owner)
                .unwrap();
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
            for role in [ValueOperationRoleV1::Make, ValueOperationRoleV1::Project] {
                let operation = actual
                    .types
                    .api
                    .operations
                    .iter()
                    .find(|operation| operation.type_id == secret && operation.role == role)
                    .unwrap();
                assert_eq!(operation.visibility, TargetVisibilityV1::OwnerModule);
                if role == ValueOperationRoleV1::Project {
                    assert_eq!(operation.signature.returns, TargetTypeRefV1::Graph(boolean));
                    assert_eq!(
                        operation.signature.parameters[0].ownership,
                        Ownership::Borrow
                    );
                }
            }
            let equal = actual
                .types
                .api
                .operations
                .iter()
                .find(|operation| {
                    operation.type_id == secret && operation.role == ValueOperationRoleV1::Equal
                })
                .unwrap();
            assert_eq!(equal.signature.returns, TargetTypeRefV1::Graph(boolean));
            assert_eq!(equal.visibility, TargetVisibilityV1::Public);
            assert_eq!(
                equal.signature.parameters,
                [
                    TargetParameterV1 {
                        r#type: TargetTypeRefV1::Graph(secret),
                        ownership: Ownership::Borrow
                    },
                    TargetParameterV1 {
                        r#type: TargetTypeRefV1::Graph(secret),
                        ownership: Ownership::Borrow
                    }
                ]
            );
            for member in ["item0", "item1"] {
                let getter = actual
                    .types
                    .api
                    .operations
                    .iter()
                    .find(|operation| {
                        operation.type_id == pair
                            && operation.role == ValueOperationRoleV1::Project
                            && operation.member.as_deref() == Some(member)
                    })
                    .unwrap();
                assert_eq!(getter.signature.returns, TargetTypeRefV1::Graph(boolean));
                assert_eq!(
                    getter.signature.parameters[0].r#type,
                    TargetTypeRefV1::Graph(pair)
                );
            }
            for id in [secret, boolean, unit, pair] {
                let clone = actual
                    .types
                    .api
                    .operations
                    .iter()
                    .find(|operation| {
                        operation.type_id == id && operation.role == ValueOperationRoleV1::Clone
                    })
                    .unwrap();
                assert_eq!(clone.signature.returns, TargetTypeRefV1::Graph(id));
                let release = actual
                    .types
                    .api
                    .operations
                    .iter()
                    .find(|operation| {
                        operation.type_id == id && operation.role == ValueOperationRoleV1::Release
                    })
                    .unwrap();
                assert_eq!(release.signature.returns, TargetTypeRefV1::Graph(unit));
                assert_eq!(release.signature.parameters[0].ownership, Ownership::Own);
            }
            let names: Vec<_> = actual
                .types
                .api
                .operations
                .iter()
                .map(|operation| operation.target.name.clone())
                .collect();
            let mut names = names;
            names.sort();
            if let Some(prior) = &prior {
                assert_eq!(prior, &names);
            } else {
                prior = Some(names);
            }
            if let Some(directory) = std::env::var_os("LWY_TASK55_EMIT_DERIVED_VALUES_PATH") {
                let directory = std::path::PathBuf::from(directory).join(if secret == TypeId(4) {
                    "original"
                } else {
                    "renumbered"
                });
                for file in &actual.types.rendered.files {
                    let path = directory.join(&file.path);
                    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                    std::fs::write(path, &file.bytes).unwrap();
                }
            }
        });
    }
}
