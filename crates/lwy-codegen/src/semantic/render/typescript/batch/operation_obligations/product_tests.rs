//! Product omissions are checked against source facts with all other keys retained.
use crate::semantic::render::typescript::support::test_support::Continue;
use super::*;
use crate::semantic::render_control::*;

fn tuple_request() -> TypeEmissionRequest {
    let mut request = super::super::super::text::tests::request();
    request.graph.nodes = vec![
        TypeNode {
            id: TypeId(1),
            origin: OriginId(1),
            shape: TypeShape::Scalar(ScalarKind::Bool),
            derives: vec![],
        },
        TypeNode {
            id: TypeId(2),
            origin: OriginId(2),
            shape: TypeShape::Tuple(vec![TypeId(1), TypeId(1)]),
            derives: vec![],
        },
    ];
    request.graph.roots = vec![TypeId(2)];
    request
}

fn check_tuple(omitted: Option<(Role, Option<&str>)>) -> Result<(), SourceTypeRenderErrorV1> {
    let request = tuple_request();
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let facts: Vec<_> = [
        (Role::Make, None),
        (Role::Project, Some("item0")),
        (Role::Project, Some("item1")),
        (Role::Clone, None),
        (Role::Release, None),
    ]
    .into_iter()
    .filter(|key| Some(*key) != omitted)
    .map(|(role, member)| OperationFact {
        type_id: TypeId(2),
        role,
        member,
        origin: OriginId(2),
    })
    .collect();
    check_facts(&request, &facts, &mut owner)
}

fn missing(error: SourceTypeRenderErrorV1) {
    let SourceTypeRenderErrorV1::Rejected(error) = error else {
        panic!("missing tuple operation");
    };
    assert_eq!(error.code, RenderRejectCode::GraphInvalid);
    assert_eq!(error.diagnostics[0].origin, Some(OriginId(2)));
}

#[test]
fn complete_tuple_keys_are_accepted() {
    check_tuple(None).unwrap();
}

#[test]
fn tuple_make_cannot_disappear_while_items_and_lifetimes_remain() {
    missing(check_tuple(Some((Role::Make, None))).unwrap_err());
}

#[test]
fn same_typed_tuple_item_cannot_disappear_while_other_keys_remain() {
    for member in ["item0", "item1"] {
        missing(check_tuple(Some((Role::Project, Some(member)))).unwrap_err());
    }
}
