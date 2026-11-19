use crate::support;
use lwy_codegen::semantic::{graph::*, request::*};

pub fn append(r: &mut TypeEmissionRequest) {
    let mut name = support::field("name", 24, true);
    name.wire_name = "display-name".into();
    r.graph.nodes.extend([
        support::node(
            400,
            TypeShape::Record {
                identity: support::identity("Patch", DeclarationKind::Record),
                fields: vec![
                    support::field("count", 7, false),
                    name,
                    support::field("payload", 700, true),
                ],
            },
        ),
        support::node(
            410,
            TypeShape::Union {
                identity: support::identity("Tree", DeclarationKind::Union),
                tag: "kind".into(),
                cases: vec![
                    UnionCase {
                        name: "leaf".into(),
                        tag: "l".into(),
                        constructor_visibility: Visibility::Public,
                        fields: vec![support::field("value", 7, false)],
                    },
                    UnionCase {
                        name: "branch".into(),
                        tag: "b".into(),
                        constructor_visibility: Visibility::Public,
                        fields: vec![support::field("children", 411, false)],
                    },
                ],
            },
        ),
        support::node(411, TypeShape::List(TypeId(410))),
        support::node(
            420,
            TypeShape::Enum {
                identity: support::identity("ScalarKey", DeclarationKind::Enum),
                cases: vec![
                    EnumCase {
                        name: "composed".into(),
                        wire_name: "é".into(),
                        constructor_visibility: Visibility::Public,
                    },
                    EnumCase {
                        name: "decomposed".into(),
                        wire_name: "e\u{301}".into(),
                        constructor_visibility: Visibility::Public,
                    },
                    EnumCase {
                        name: "private".into(),
                        wire_name: "private".into(),
                        constructor_visibility: Visibility::Private,
                    },
                ],
            },
        ),
        support::node(
            430,
            TypeShape::Newtype {
                identity: support::identity("Hidden", DeclarationKind::Newtype),
                underlying: TypeId(7),
            },
        ),
    ]);
}
