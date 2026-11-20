//! The common preparation owns equivalence; renderer aliases keep the real graph ID.
use super::super::super::{
    family_source::*, native_types::*, representation, text::*, tokens::Tokens,
};
use super::*;
use crate::semantic::render::typescript::support::test_support::*;
use crate::semantic::{
    graph::*, render_control::*, request::*, target_resource::*, target_types::*,
};
#[test]
fn library_nominal_reuses_only_the_same_prepared_graph_owner() {
    for foreign in [false, true] {
        let mut request = super::super::super::text::tests::request();
        request.limits.steps = 100_000_000;
        request.origins.entries.push(OriginEntry {
            id: OriginId(1),
            source: None,
            parents: vec![],
            transform: OriginTransform::Synthetic,
            symbol: None,
            instance: None,
            helper: None,
        });
        let declaration = frame();
        request.module_names.push(ModuleName {
            module: declaration.module.clone(),
            target: vec!["types".into()],
        });
        let identity = ConcreteTypeIdentity {
            declaration: declaration.clone(),
            type_arguments: vec![],
            const_arguments: vec![],
            argument_order: vec![],
        };
        request.graph.nodes = vec![
            TypeNode {
                id: TypeId(5),
                origin: OriginId(1),
                derives: vec![],
                shape: TypeShape::Scalar(ScalarKind::Bool),
            },
            TypeNode {
                id: TypeId(41),
                origin: OriginId(1),
                derives: vec![],
                shape: TypeShape::Record {
                    identity,
                    fields: vec![RenderedField {
                        name: "flag".into(),
                        wire_name: "flag".into(),
                        ty: TypeId(5),
                        optional: false,
                        visibility: Visibility::Public,
                        origin: OriginId(1),
                    }],
                },
            },
        ];
        request.graph.roots = vec![TypeId(41)];
        let mut source = declaration.clone();
        if foreign {
            source.module.package.source = Digest("9".repeat(64));
        }
        let reference = TargetTypeRefV1::Library {
            declaration: source.clone(),
            arguments: vec![],
        };
        let mut declarations = vec![DeclarationBindingV1 {
            symbol: declaration,
            origin: OriginId(1),
            body: DeclarationBodyV1::Type {
                type_parameters: vec![],
                const_parameters: vec![],
                codec_profile_parameters: vec![],
            },
        }];
        if foreign {
            declarations.push(DeclarationBindingV1 {
                symbol: source.clone(),
                origin: OriginId(1),
                body: DeclarationBodyV1::Type {
                    type_parameters: vec![],
                    const_parameters: vec![],
                    codec_profile_parameters: vec![],
                },
            });
        }
        let inputs = TargetResourceInputsV1 {
            declarations,
            support_types: vec![SupportTypeDefinitionV1 {
                reference: reference.clone(),
                origin: OriginId(1),
                derives: vec![],
                shape: SupportTypeShapeV1::Record {
                    identity: ProjectedIdentityV1 {
                        declaration: source,
                        type_arguments: vec![],
                        const_arguments: vec![],
                        argument_order: vec![],
                    },
                    fields: vec![ProjectedFieldV1 {
                        name: "flag".into(),
                        wire_name: "flag".into(),
                        ty: TargetTypeRefV1::Graph(TypeId(5)),
                        optional: false,
                        visibility: Visibility::Public,
                        origin: OriginId(1),
                    }],
                },
            }],
        };
        let control = SourceRenderControlV1 {
            probe: &Continue,
            max_work_between_polls: 1,
        };
        with_assembly(&request, &control, |base, validation, owner| {
            let options = TargetTypeAssemblyOptionsV1 {
                internal_hasher: base.internal_hasher,
                resource_inputs: &inputs,
                ..*base
            };
            let view = prepare_target_type_view_with_work_v1(&request, &options, validation, owner)
                .unwrap();
            let ir = representation::type_ir(&view, owner).unwrap();
            let native: Vec<_> = ir
                .iter()
                .map(|ty| NativeType {
                    source: ty,
                    name: if ty.id == TypeId(5) {
                        "Flag"
                    } else {
                        "RecordValue"
                    },
                    binding: if ty.id == TypeId(5) {
                        "flagBinding"
                    } else {
                        "recordBinding"
                    },
                    wrapper: if ty.id == TypeId(5) {
                        "unusedFlag"
                    } else {
                        "recordWrapper"
                    },
                })
                .collect();
            let names = [SupportNames {
                local: "LibraryRecord".into(),
                binding: "libraryBinding".into(),
                wrapper: "libraryWrapper".into(),
                declaration: "libraryDeclaration".into(),
            }];
            let images = plan(&inputs.support_types, &names, &native, &[], owner).unwrap();
            if foreign {
                assert!(matches!(images[0].kind, SupportKind::Stored));
            } else {
                assert!(matches!(images[0].kind, SupportKind::Alias(TypeId(41))));
            }
            let families = FamilyInput {
                types: &native,
                support: &images,
                namespaces: NativeNamespaces {
                    runtime: "Runtime",
                    values: "Values",
                    standard: "Standard",
                },
                representations_name: "Representations",
            };
            let mut tokens = Tokens::new();
            image_binding(
                &mut tokens,
                super::super::super::signature_plan::ReferencePlan::Supplied(&reference),
                &families,
                owner,
            )
            .unwrap();
            let tokens = tokens.finish();
            let text = emit_typescript_declaration_text_with_work_v1(
                &[TypeScriptDeclarationV1 {
                    tokens: &tokens,
                    origin: OriginId(1),
                }],
                owner,
            )
            .unwrap();
            assert_eq!(
                text.bytes,
                if foreign {
                    b"libraryBinding.value".as_slice()
                } else {
                    b"recordBinding.value".as_slice()
                }
            );
        });
    }
}
