//! Constructor signatures derive from actual checked operands, not expected API rows.
use crate::semantic::render::typescript::support::test_support::*;
use super::*;
use crate::semantic::{
    graph::*, render_control::*, request::*, target_resource::*, target_types::*,
};

fn request(shapes: Vec<(u32, TypeShape)>) -> TypeEmissionRequest {
    let mut request = super::super::super::text::tests::request();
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
    request.graph.nodes = shapes
        .into_iter()
        .map(|(id, shape)| TypeNode {
            id: TypeId(id),
            origin: OriginId(1),
            derives: vec![],
            shape,
        })
        .collect();
    request
}

#[test]
fn affine_success_does_not_make_the_ordinary_error_parameter_owning() {
    let request = request(vec![
        (1, TypeShape::Scalar(ScalarKind::Unit)),
        (
            2,
            TypeShape::Task {
                success: TypeId(1),
                error: TypeId(1),
            },
        ),
        (
            3,
            TypeShape::Result {
                ok: TypeId(2),
                error: TypeId(1),
            },
        ),
        (
            4,
            TypeShape::Outcome {
                success: TypeId(3),
                error: TypeId(1),
            },
        ),
    ]);
    let control = SourceRenderControlV1 {
        probe: &Continue,
        max_work_between_polls: 1,
    };
    with_type_view(&request, &control, |view, owner| {
        owner.unit().unwrap();
        let spent = owner.performed();
        let plans = constructors(view, owner).unwrap();
        assert!(owner.performed() > spent);
        for (id, success, failure, payload) in [(3, "ok", "err", 2), (4, "success", "failure", 3)] {
            let find = |member| {
                plans
                    .iter()
                    .find(|plan| {
                        plan.source.node.id == TypeId(id)
                            && plan.source.member.as_deref() == Some(member)
                    })
                    .unwrap()
            };
            let success = find(success).signature.read();
            assert_eq!(
                success.parameters,
                [TargetParameterV1 {
                    r#type: TargetTypeRefV1::Graph(TypeId(payload)),
                    ownership: Ownership::Own
                }]
            );
            let failure = find(failure).signature.read();
            assert_eq!(
                failure.parameters,
                [TargetParameterV1 {
                    r#type: TargetTypeRefV1::Graph(TypeId(1)),
                    ownership: Ownership::Value
                }]
            );
            assert_eq!(success.return_ownership, ReturnOwnership::Owned);
            assert_eq!(failure.return_ownership, ReturnOwnership::Owned);
            assert_eq!(failure.returns, TargetTypeRefV1::Graph(TypeId(id)));
        }
        for member in ["denied", "cancelled", "deadline", "unavailable"] {
            let plan = plans
                .iter()
                .find(|plan| {
                    plan.source.node.id == TypeId(4)
                        && plan.source.member.as_deref() == Some(member)
                })
                .unwrap();
            assert!(plan.signature.read().parameters.is_empty());
            assert_eq!(
                plan.signature.read().return_ownership,
                ReturnOwnership::Owned
            );
        }
        let ordinary = lifecycle(view, owner).unwrap();
        assert!(
            ordinary
                .iter()
                .all(|operation| operation.source.node.id == TypeId(1))
        );
        assert!(
            ordinary
                .iter()
                .any(|operation| operation.source.role == ValueOperationRoleV1::Clone)
        );
        assert!(
            ordinary
                .iter()
                .any(|operation| operation.source.role == ValueOperationRoleV1::Release)
        );
    });
}

#[test]
fn optional_fields_use_real_presence_references_and_missing_support_rejects() {
    for presence in [Presence::Graph, Presence::Library, Presence::Missing] {
        let declaration = frame();
        let mut request = request(vec![
            (1, TypeShape::Scalar(ScalarKind::Bool)),
            (
                2,
                TypeShape::Record {
                    identity: ConcreteTypeIdentity {
                        declaration: declaration.clone(),
                        type_arguments: vec![],
                        const_arguments: vec![],
                        argument_order: vec![],
                    },
                    fields: vec![RenderedField {
                        name: "flag".into(),
                        wire_name: "transport".into(),
                        ty: TypeId(1),
                        optional: true,
                        visibility: Visibility::Private,
                        origin: OriginId(1),
                    }],
                },
            ),
        ]);
        request.module_names.push(ModuleName {
            module: declaration.module.clone(),
            target: vec!["types".into()],
        });
        if matches!(presence, Presence::Graph) {
            request.graph.nodes.push(TypeNode {
                id: TypeId(9),
                origin: OriginId(1),
                derives: vec![],
                shape: TypeShape::Presence(TypeId(1)),
            });
        }
        let control = SourceRenderControlV1 {
            probe: &Continue,
            max_work_between_polls: 1,
        };
        with_assembly(&request, &control, |base, validation, owner| {
            let mut optional = declaration.clone();
            optional.kind = DeclarationKind::Alias;
            optional.declaration_path = vec!["HPresence".into()];
            let reference = TargetTypeRefV1::Library {
                declaration: optional.clone(),
                arguments: vec![],
            };
            let body = || DeclarationBodyV1::Type {
                type_parameters: vec![],
                const_parameters: vec![],
                codec_profile_parameters: vec![],
            };
            let mut inputs = TargetResourceInputsV1 {
                declarations: vec![DeclarationBindingV1 {
                    symbol: declaration.clone(),
                    origin: OriginId(1),
                    body: body(),
                }],
                support_types: vec![],
            };
            if matches!(presence, Presence::Library) {
                inputs.declarations.push(DeclarationBindingV1 {
                    symbol: optional,
                    origin: OriginId(1),
                    body: body(),
                });
                inputs.support_types.push(SupportTypeDefinitionV1 {
                    reference: reference.clone(),
                    origin: OriginId(1),
                    derives: vec![],
                    shape: SupportTypeShapeV1::Presence(TargetTypeRefV1::Graph(TypeId(1))),
                });
            }
            let options = TargetTypeAssemblyOptionsV1 {
                internal_hasher: base.internal_hasher,
                resource_inputs: &inputs,
                ..*base
            };
            let view = prepare_target_type_view_with_work_v1(&request, &options, validation, owner)
                .unwrap();
            let actual = constructors(&view, owner);
            if matches!(presence, Presence::Missing) {
                assert!(
                    matches!(actual, Err(SourceTypeRenderErrorV1::Rejected(error)) if error.code == crate::semantic::validate::RenderRejectCode::MissingHelper)
                );
                return;
            }
            let actual = actual.unwrap();
            let record = actual
                .iter()
                .find(|plan| plan.source.node.id == TypeId(2))
                .unwrap();
            let expected = match presence {
                Presence::Graph => TargetTypeRefV1::Graph(TypeId(9)),
                Presence::Library => reference,
                Presence::Missing => unreachable!(),
            };
            assert_eq!(
                record.signature.read().parameters,
                [TargetParameterV1 {
                    r#type: expected.clone(),
                    ownership: Ownership::Value
                }]
            );
            assert_eq!(
                record.signature.read().returns,
                TargetTypeRefV1::Graph(TypeId(2))
            );
            assert_eq!(record.source.node.origin, OriginId(1));
            let members = members(&view, owner).unwrap();
            let projection = members
                .iter()
                .find(|entry| entry.source.role == ValueOperationRoleV1::Project)
                .unwrap();
            assert_eq!(projection.source.member.as_deref(), Some("flag"));
            assert_eq!(projection.signature.read().returns, expected);
            assert_eq!(
                projection.signature.read().parameters[0].ownership,
                Ownership::Borrow
            );
            let update = members
                .iter()
                .find(|entry| entry.source.role == ValueOperationRoleV1::Update)
                .unwrap();
            assert_eq!(update.signature.read().parameters[1].r#type, expected);
            assert_eq!(
                update.signature.read().returns,
                TargetTypeRefV1::Graph(TypeId(2))
            );
        });
    }
}
#[derive(Clone, Copy)]
enum Presence {
    Graph,
    Library,
    Missing,
}

#[test]
fn tuple_projection_preserves_each_constant_index_with_equal_child_types() {
    let request = request(vec![
        (1, TypeShape::Scalar(ScalarKind::Bool)),
        (2, TypeShape::Tuple(vec![TypeId(1), TypeId(1)])),
    ]);
    let control = SourceRenderControlV1 {
        probe: &Continue,
        max_work_between_polls: 1,
    };
    with_type_view(&request, &control, |view, owner| {
        let actual = members(view, owner).unwrap();
        for member in ["item0", "item1"] {
            let operation = actual
                .iter()
                .find(|operation| operation.source.member.as_deref() == Some(member))
                .unwrap();
            assert_eq!(operation.source.role, ValueOperationRoleV1::Project);
            assert_eq!(
                operation.signature.read().parameters,
                [TargetParameterV1 {
                    r#type: TargetTypeRefV1::Graph(TypeId(2)),
                    ownership: Ownership::Borrow
                }]
            );
            assert_eq!(
                operation.signature.read().returns,
                TargetTypeRefV1::Graph(TypeId(1))
            );
        }
    });
}

#[cfg(test)]
mod equality;
#[cfg(test)]
mod equality_tests;
#[cfg(test)]
mod lifecycle;
#[cfg(test)]
mod lifecycle_tests;

#[cfg(test)]
pub(in crate::semantic::render::typescript) use equality::equality;
#[cfg(test)]
pub(in crate::semantic::render::typescript) use lifecycle::lifecycle;
