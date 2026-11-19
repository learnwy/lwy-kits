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

#[test]
fn productive_recursive_support_resolves_by_finite_tables_after_input_owners_end() {
    let (resource, admission, bundle, tree_reference, list_reference) = {
        let (request, mut types, mut projection) = fixture(None);
        let tree = symbol("Tree", DeclarationKind::Record);
        let list = symbol("List", DeclarationKind::BuiltinType);
        let tree_reference = TargetTypeRefV1::Library {
            declaration: tree.clone(),
            arguments: vec![TargetTypeRefV1::Graph(TypeId(17))],
        };
        let list_reference = TargetTypeRefV1::Library {
            declaration: list.clone(),
            arguments: vec![tree_reference.clone()],
        };
        types.api.operations[0].signature.returns = tree_reference.clone();
        let inputs = TargetResourceInputsV1 {
            declarations: vec![
                DeclarationBindingV1 {
                    symbol: tree.clone(),
                    origin: OriginId(1),
                    body: DeclarationBodyV1::Type {
                        type_parameters: vec![TypeParameterDecl {
                            name: "T".into(),
                            bounds: vec![],
                        }],
                        const_parameters: vec![],
                        codec_profile_parameters: vec![],
                    },
                },
                DeclarationBindingV1 {
                    symbol: list,
                    origin: OriginId(1),
                    body: DeclarationBodyV1::Type {
                        type_parameters: vec![TypeParameterDecl {
                            name: "T".into(),
                            bounds: vec![],
                        }],
                        const_parameters: vec![],
                        codec_profile_parameters: vec![],
                    },
                },
            ],
            support_types: vec![
                SupportTypeDefinitionV1 {
                    reference: tree_reference.clone(),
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
                            ty: list_reference.clone(),
                            optional: false,
                            visibility: Visibility::Private,
                            origin: OriginId(1),
                        }],
                    },
                },
                SupportTypeDefinitionV1 {
                    reference: list_reference.clone(),
                    origin: OriginId(1),
                    derives: vec![],
                    shape: ProjectedTypeShapeV1::List(tree_reference.clone()),
                },
            ],
        };
        let probe = Continue;
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 1,
        };
        let mut work = SourceTargetWorkV1::new(&request, &control, None).unwrap();
        work.unit().unwrap();
        let closure =
            target_definition_closure_with_work_v1(&request, &types.api, &inputs, &mut work)
                .unwrap();
        projection.declarations = closure.declarations;
        projection.definitions = closure.definitions;
        projection.type_map = closure.type_map;
        let resource =
            target_type_resource_with_work_v1(&request, &types, &projection, &mut work).unwrap();
        let admission = admission(&resource, projection.binding, request.limits);
        (
            resource,
            admission,
            Bundle(types.rendered.files),
            tree_reference,
            list_reference,
        )
    };
    let reader = read_target_type_resource_v1(&resource.bytes, &admission, &bundle).unwrap();
    let tree = reader.resolve(&tree_reference).unwrap();
    let list = reader.resolve(&list_reference).unwrap();
    assert_ne!(tree, list);
    let DefinitionBodyV1::LibraryInstance {
        shape: ProjectedTypeShapeV1::Record { fields, identity },
        ..
    } = &reader.definition(tree).unwrap().body
    else {
        panic!("complete tree support body required");
    };
    assert_eq!(fields[0].ty, list);
    assert_eq!(identity.type_arguments, [DefinitionIdV1(0)]);
    assert!(
        matches!(&reader.definition(list).unwrap().body,DefinitionBodyV1::LibraryInstance{shape:ProjectedTypeShapeV1::List(child),..}if *child==tree)
    );
}

#[test]
fn distinct_array_consts_and_sparse_original_ids_remain_distinct() {
    let (mut request, types, mut projection) = fixture(None);
    request.graph.nodes.insert(
        0,
        TypeNode {
            id: TypeId(2),
            origin: OriginId(1),
            shape: TypeShape::Scalar(ScalarKind::UInt8),
            derives: vec![],
        },
    );
    for (id, length) in [(9, 3), (10, 4)] {
        request.graph.nodes.push(TypeNode {
            id: TypeId(id),
            origin: OriginId(1),
            shape: TypeShape::Array {
                element: TypeId(2),
                length,
            },
            derives: vec![],
        });
    }
    let ids = [TypeId(2), TypeId(9), TypeId(10), TypeId(17)];
    projection.type_map = ids
        .iter()
        .enumerate()
        .map(|(index, id)| TypeMapEntryV1 {
            type_id: *id,
            definition: DefinitionIdV1(index as u32),
        })
        .collect();
    projection.definitions = ids
        .iter()
        .enumerate()
        .map(|(index, id)| DefinitionV1 {
            id: DefinitionIdV1(index as u32),
            body: DefinitionBodyV1::RequestNode { type_id: *id },
        })
        .collect();
    projection.operation_links[0].definition = DefinitionIdV1(3);
    let resource = target_type_resource_v1(&request, &types, &projection).unwrap();
    let admission = admission(&resource, projection.binding, request.limits);
    let reader =
        read_target_type_resource_v1(&resource.bytes, &admission, &Bundle(types.rendered.files))
            .unwrap();
    assert!(matches!(
        reader.graph_node(TypeId(9)).unwrap().shape,
        TypeShape::Array { length: 3, .. }
    ));
    assert!(matches!(
        reader.graph_node(TypeId(10)).unwrap().shape,
        TypeShape::Array { length: 4, .. }
    ));
    assert_ne!(
        reader.resolve(&TargetTypeRefV1::Graph(TypeId(9))).unwrap(),
        reader.resolve(&TargetTypeRefV1::Graph(TypeId(10))).unwrap()
    );
}
