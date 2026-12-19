//! Eq is request-driven and resolves only actual graph or supplied Boolean support.
use super::*;
use crate::semantic::render::typescript::support::test_support::*;
use crate::semantic::{
    graph::*, render_control::*, request::*, target_resource::*, target_types::*,
};

#[test]
fn equality_requires_a_requested_derive_and_real_boolean_result() {
    for boolean in [
        BooleanSource::Graph,
        BooleanSource::Library,
        BooleanSource::Missing,
        BooleanSource::NotRequested,
    ] {
        let mut request = crate::semantic::render::typescript::text::tests::request();
        request.limits.steps = 20_000_000;
        request.limits.artifact_bytes = 200_000;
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
            derives: if matches!(boolean, BooleanSource::NotRequested) {
                vec![]
            } else {
                vec![Derive {
                    protocol: "Eq".into(),
                    codec_profile: None,
                }]
            },
            shape: TypeShape::Scalar(ScalarKind::Unit),
        });
        if matches!(boolean, BooleanSource::Graph) {
            request.graph.nodes.push(TypeNode {
                id: TypeId(3),
                origin: OriginId(1),
                derives: vec![],
                shape: TypeShape::Scalar(ScalarKind::Bool),
            });
        }
        let control = SourceRenderControlV1 {
            probe: &Continue,
            max_work_between_polls: 1,
        };
        with_assembly(&request, &control, |base, validation, owner| {
            let mut declaration = frame();
            declaration.kind = DeclarationKind::Alias;
            declaration.declaration_path = vec!["BooleanSupport".into()];
            let reference = TargetTypeRefV1::Library {
                declaration: declaration.clone(),
                arguments: vec![],
            };
            let mut inputs = TargetResourceInputsV1 {
                declarations: vec![],
                support_types: vec![],
            };
            if matches!(boolean, BooleanSource::Library) {
                inputs.declarations.push(DeclarationBindingV1 {
                    symbol: declaration,
                    origin: OriginId(1),
                    body: DeclarationBodyV1::Type {
                        type_parameters: vec![],
                        const_parameters: vec![],
                        codec_profile_parameters: vec![],
                    },
                });
                inputs.support_types.push(SupportTypeDefinitionV1 {
                    reference: reference.clone(),
                    origin: OriginId(1),
                    derives: vec![],
                    shape: SupportTypeShapeV1::Scalar(ScalarKind::Bool),
                });
            }
            let options = TargetTypeAssemblyOptionsV1 {
                internal_hasher: base.internal_hasher,
                resource_inputs: &inputs,
                ..*base
            };
            let view = prepare_target_type_view_with_work_v1(&request, &options, validation, owner)
                .unwrap();
            let actual = equality(&view, owner);
            if matches!(boolean, BooleanSource::Missing) {
                assert!(
                    matches!(actual, Err(SourceTypeRenderErrorV1::Rejected(error)) if error.code == crate::semantic::validate::RenderRejectCode::MissingHelper)
                );
                return;
            }
            let actual = actual.unwrap();
            if matches!(boolean, BooleanSource::NotRequested) {
                assert!(actual.is_empty());
                return;
            }
            let entry = actual
                .iter()
                .find(|entry| {
                    entry.source.node.id == TypeId(1)
                        && entry.source.role == ValueOperationRoleV1::Equal
                })
                .unwrap();
            assert_eq!(
                entry.signature.read().parameters,
                [
                    TargetParameterV1 {
                        r#type: TargetTypeRefV1::Graph(TypeId(1)),
                        ownership: Ownership::Borrow
                    },
                    TargetParameterV1 {
                        r#type: TargetTypeRefV1::Graph(TypeId(1)),
                        ownership: Ownership::Borrow
                    }
                ]
            );
            assert_eq!(
                entry.signature.read().returns,
                if matches!(boolean, BooleanSource::Library) {
                    reference
                } else {
                    TargetTypeRefV1::Graph(TypeId(3))
                }
            );
        });
    }
}
#[derive(Clone, Copy)]
enum BooleanSource {
    Graph,
    Library,
    Missing,
    NotRequested,
}
