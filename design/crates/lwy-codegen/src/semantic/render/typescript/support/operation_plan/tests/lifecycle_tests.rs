//! Release uses real Unit definitions and never synthesizes a support declaration.
use super::*;
use crate::semantic::render::typescript::support::test_support::*;
use crate::semantic::{
    graph::*, render_control::*, request::*, target_resource::*, target_types::*,
};

#[test]
fn ordinary_lifecycle_resolves_real_unit_and_rejects_missing_support() {
    for unit in [
        UnitSource::Scalar,
        UnitSource::Tuple,
        UnitSource::Library,
        UnitSource::Missing,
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
            derives: vec![],
            shape: TypeShape::Scalar(ScalarKind::Bool),
        });
        if matches!(unit, UnitSource::Scalar | UnitSource::Tuple) {
            request.graph.nodes.push(TypeNode {
                id: TypeId(9),
                origin: OriginId(1),
                derives: vec![],
                shape: if matches!(unit, UnitSource::Scalar) {
                    TypeShape::Scalar(ScalarKind::Unit)
                } else {
                    TypeShape::Tuple(vec![])
                },
            });
        }
        let control = SourceRenderControlV1 {
            probe: &Continue,
            max_work_between_polls: 1,
        };
        with_assembly(&request, &control, |base, validation, owner| {
            let mut declaration = frame();
            declaration.kind = DeclarationKind::Alias;
            declaration.declaration_path = vec!["UnitSupport".into()];
            let reference = TargetTypeRefV1::Library {
                declaration: declaration.clone(),
                arguments: vec![],
            };
            let mut inputs = TargetResourceInputsV1 {
                declarations: vec![],
                support_types: vec![],
            };
            if matches!(unit, UnitSource::Library) {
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
                    shape: SupportTypeShapeV1::Tuple(vec![]),
                });
            }
            let options = TargetTypeAssemblyOptionsV1 {
                internal_hasher: base.internal_hasher,
                resource_inputs: &inputs,
                ..*base
            };
            let view = prepare_target_type_view_with_work_v1(&request, &options, validation, owner)
                .unwrap();
            let actual = lifecycle(&view, owner);
            if matches!(unit, UnitSource::Missing) {
                assert!(
                    matches!(actual, Err(SourceTypeRenderErrorV1::Rejected(error)) if error.code == crate::semantic::validate::RenderRejectCode::MissingHelper)
                );
                return;
            }
            let operations = actual.unwrap();
            let clone = operations
                .iter()
                .find(|entry| {
                    entry.source.node.id == TypeId(1)
                        && entry.source.role == ValueOperationRoleV1::Clone
                })
                .unwrap()
                .signature
                .read();
            assert_eq!(
                clone.parameters,
                [TargetParameterV1 {
                    r#type: TargetTypeRefV1::Graph(TypeId(1)),
                    ownership: Ownership::Borrow
                }]
            );
            assert_eq!(clone.returns, TargetTypeRefV1::Graph(TypeId(1)));
            let release = operations
                .iter()
                .find(|entry| {
                    entry.source.node.id == TypeId(1)
                        && entry.source.role == ValueOperationRoleV1::Release
                })
                .unwrap()
                .signature
                .read();
            assert_eq!(release.parameters[0].ownership, Ownership::Own);
            assert_eq!(
                release.returns,
                if matches!(unit, UnitSource::Library) {
                    reference
                } else {
                    TargetTypeRefV1::Graph(TypeId(9))
                }
            );
            assert_eq!(release.return_ownership, ReturnOwnership::Value);
        });
    }
}

#[derive(Clone, Copy)]
enum UnitSource {
    Scalar,
    Tuple,
    Library,
    Missing,
}
