#[path = "target-resource-support/mod.rs"]
mod support;
use lwy_codegen::semantic::{
    graph::*, render_control::*, request::*, target_resource::*, target_types::*,
};
use support::*;
struct Continue;
impl RenderControlProbeV1 for Continue {
    fn poll(&self) -> RenderControlStateV1 {
        RenderControlStateV1::Continue
    }
}
fn support_inputs() -> (
    TypeEmissionRequest,
    TargetTypesV1,
    TargetResourceProjectionV1,
    TargetResourceInputsV1,
) {
    let (mut request, mut types, projection) = fixture(None);
    request.graph.nodes.push(TypeNode {
        id: TypeId(18),
        origin: OriginId(1),
        shape: TypeShape::Scalar(ScalarKind::UInt8),
        derives: vec![],
    });
    let tree = symbol("Tree", DeclarationKind::Record);
    let list = symbol("List", DeclarationKind::BuiltinType);
    let tree_ref = TargetTypeRefV1::Library {
        declaration: tree.clone(),
        arguments: vec![TargetTypeRefV1::Graph(TypeId(17))],
    };
    let list_ref = TargetTypeRefV1::Library {
        declaration: list.clone(),
        arguments: vec![tree_ref.clone()],
    };
    types.api.operations[0].signature.returns = tree_ref.clone();
    let declarations = [tree.clone(), list]
        .into_iter()
        .map(|symbol| DeclarationBindingV1 {
            symbol,
            origin: OriginId(1),
            body: DeclarationBodyV1::Type {
                type_parameters: vec![TypeParameterDecl {
                    name: "T".into(),
                    bounds: vec![],
                }],
                const_parameters: vec![],
                codec_profile_parameters: vec![],
            },
        })
        .collect();
    let support_types = vec![
        SupportTypeDefinitionV1 {
            reference: tree_ref,
            origin: OriginId(1),
            derives: vec![],
            shape: ProjectedTypeShapeV1::Record {
                identity: ProjectedIdentityV1 {
                    declaration: tree,
                    type_arguments: vec![TargetTypeRefV1::Graph(TypeId(17))],
                    const_arguments: vec![],
                    argument_order: vec![NominalArgumentV1::Type],
                },
                fields: vec![ProjectedFieldV1 {
                    name: "children".into(),
                    wire_name: "children".into(),
                    ty: list_ref.clone(),
                    optional: false,
                    visibility: Visibility::Private,
                    origin: OriginId(1),
                }],
            },
        },
        SupportTypeDefinitionV1 {
            reference: list_ref,
            origin: OriginId(1),
            derives: vec![],
            shape: ProjectedTypeShapeV1::List(TargetTypeRefV1::Library {
                declaration: symbol("Tree", DeclarationKind::Record),
                arguments: vec![TargetTypeRefV1::Graph(TypeId(17))],
            }),
        },
    ];
    (
        request,
        types,
        projection,
        TargetResourceInputsV1 {
            declarations,
            support_types,
        },
    )
}
#[test]
fn support_reference_and_nominal_body_share_the_exact_declaration_and_resolved_arguments() {
    let (request, types, mut projection, inputs) = support_inputs();
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let closure = target_definition_closure_v1(&request, &types.api, &inputs, &control).unwrap();
    projection.declarations = closure.declarations;
    projection.definitions = closure.definitions;
    projection.type_map = closure.type_map;
    let mut resource = target_type_resource_v1(&request, &types, &projection).unwrap();
    let mut admission = admission(
        &resource,
        projection.binding.clone(),
        request.limits.clone(),
    );
    let reader = read_target_type_resource_v1(
        &resource.bytes,
        &admission,
        &Bundle(types.rendered.files.clone()),
    )
    .unwrap();
    let id = reader.resolve(&inputs.support_types[0].reference).unwrap();
    assert!(
        matches!(&reader.definition(id).unwrap().body,DefinitionBodyV1::LibraryInstance{shape:ProjectedTypeShapeV1::Record{identity,..},..}if identity.type_arguments==[DefinitionIdV1(0)])
    );
    for case in 0..2 {
        let mut invalid = inputs.clone();
        let mut other = invalid.declarations[0].clone();
        other.symbol = symbol("OtherTree", DeclarationKind::Record);
        invalid.declarations.push(other.clone());
        let ProjectedTypeShapeV1::Record { identity, .. } = &mut invalid.support_types[0].shape
        else {
            panic!("Tree body");
        };
        if case == 0 {
            identity.type_arguments[0] = TargetTypeRefV1::Graph(TypeId(18));
        } else {
            identity.declaration = other.symbol;
        }
        assert!(
            matches!(target_definition_closure_v1(&request,&types.api,&invalid,&control),Err(SourceTypeRenderErrorV1::Rejected(error))if error.code==lwy_codegen::semantic::validate::RenderRejectCode::GraphInvalid)
        );
    }
    // No source nominal node exists: only the support body's identity is changed.
    replace(
        &mut resource,
        &mut admission,
        "\"type_arguments\":[\"0\"],\"const_arguments\":[]",
        "\"type_arguments\":[\"1\"],\"const_arguments\":[]",
    );
    assert!(matches!(
        read_target_type_resource_v1(
            &resource.bytes,
            &admission,
            &Bundle(types.rendered.files.clone())
        ),
        Err(TargetResourceReadErrorV1::GraphInvalid)
    ));
    replace(
        &mut resource,
        &mut admission,
        "\"type_arguments\":[\"1\"],\"const_arguments\":[]",
        "\"type_arguments\":[\"99\"],\"const_arguments\":[]",
    );
    assert!(matches!(
        read_target_type_resource_v1(
            &resource.bytes,
            &admission,
            &Bundle(types.rendered.files.clone())
        ),
        Err(TargetResourceReadErrorV1::MissingReference)
    ));
    let DefinitionBodyV1::LibraryInstance {
        shape: ProjectedTypeShapeV1::Record { identity, .. },
        ..
    } = &mut projection.definitions[id.0 as usize].body
    else {
        panic!("Tree body");
    };
    identity.type_arguments[0] = DefinitionIdV1(1);
    assert!(matches!(
        target_type_resource_v1(&request, &types, &projection),
        Err(TargetResourceReadErrorV1::GraphInvalid)
    ));
}
