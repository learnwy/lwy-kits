#![allow(dead_code)]
use crate::c_support::helpers::{c_abi, helpers};
use crate::support::*;
use lwy_codegen::semantic::{graph::*, render::c::*, request::*};
pub fn options() -> CRenderOptions<'static> {
    CRenderOptions {
        abi: c_abi(),
        helpers: helpers(),
        factories: vec![],
        cancelled: &|| false,
    }
}
pub fn admitted(mut r: TypeEmissionRequest) -> TypeEmissionRequest {
    r.helper_contracts = helpers().into_iter().map(|b| b.contract).collect();
    r.limits.steps = 20_000_000;
    r.limits.artifact_bytes = 4_000_000;
    r
}
pub fn native() -> (TypeEmissionRequest, CRenderOptions<'static>) {
    let mut r = tree();
    r.graph.nodes.extend([
        node(4, TypeShape::Scalar(ScalarKind::UInt64)),
        node(5, TypeShape::Scalar(ScalarKind::String)),
        node(6, TypeShape::Nullable(TypeId(5))),
        node(7, TypeShape::Scalar(ScalarKind::Json)),
        node(
            8,
            TypeShape::Record {
                identity: identity("Patch", DeclarationKind::Record),
                fields: vec![
                    field("name", 6, true),
                    field("payload", 7, true),
                    field("revision", 4, false),
                ],
            },
        ),
        node(
            9,
            TypeShape::Array {
                element: TypeId(4),
                length: 0,
            },
        ),
        node(10, TypeShape::Scalar(ScalarKind::Bool)),
        node(
            11,
            TypeShape::Record {
                identity: identity("Legacy", DeclarationKind::Record),
                fields: vec![field("enabled", 10, false)],
            },
        ),
        node(
            12,
            TypeShape::Newtype {
                identity: identity("UserId", DeclarationKind::Newtype),
                underlying: TypeId(5),
            },
        ),
        node(13, TypeShape::Scalar(ScalarKind::Regex)),
        node(14, TypeShape::Scalar(ScalarKind::Bytes)),
        node(15, TypeShape::Scalar(ScalarKind::Duration)),
        node(16, TypeShape::Scalar(ScalarKind::Scalar)),
        node(17, TypeShape::Scalar(ScalarKind::Float64)),
        node(18, TypeShape::Scalar(ScalarKind::Int32)),
        node(
            19,
            TypeShape::Map {
                key: TypeId(5),
                value: TypeId(4),
            },
        ),
        node(
            20,
            TypeShape::Map {
                key: TypeId(18),
                value: TypeId(5),
            },
        ),
        node(21, TypeShape::Set(TypeId(5))),
        node(22, TypeShape::Tuple(vec![TypeId(4), TypeId(5)])),
        node(23, TypeShape::Option(TypeId(5))),
        node(24, TypeShape::Presence(TypeId(5))),
        node(
            25,
            TypeShape::Result {
                ok: TypeId(4),
                error: TypeId(5),
            },
        ),
        node(
            26,
            TypeShape::Outcome {
                success: TypeId(4),
                error: TypeId(5),
            },
        ),
        node(
            27,
            TypeShape::Callable(Callable {
                returns: TypeId(1),
                ..callable()
            }),
        ),
        node(
            28,
            TypeShape::Codec {
                value: TypeId(2),
                profile: CodecProfile::PortableJsonV1,
            },
        ),
        node(29, TypeShape::Scalar(ScalarKind::Never)),
        node(
            30,
            TypeShape::Array {
                element: TypeId(29),
                length: 0,
            },
        ),
    ]);
    r.codecs.push(codec(8));
    for profile in [
        CodecProfile::LegacyDeclV1,
        CodecProfile::CheckedLegacyV1,
        CodecProfile::PortableJsonV1,
    ] {
        let mut c = codec(11);
        c.identity.profile = profile;
        r.codecs.push(c);
    }
    let conversion = NewtypeConversion {
        ty: TypeId(12),
        to_wire: symbol("to_wire", DeclarationKind::Function),
        from_wire: symbol("validate_wire", DeclarationKind::Function),
    };
    let mut c = codec(12);
    c.newtype_conversions.push(conversion.clone());
    r.codecs.push(c);
    for root in [19, 20, 21, 22, 23, 24, 25, 26] {
        r.codecs.push(codec(root));
    }
    r.graph.nodes.push(node(
        31,
        TypeShape::Callable(Callable {
            parameters: vec![
                Parameter {
                    ty: TypeId(4),
                    ownership: Ownership::Value,
                },
                Parameter {
                    ty: TypeId(5),
                    ownership: Ownership::Borrow,
                },
            ],
            returns: TypeId(1),
            ..callable()
        }),
    ));
    for (id, kind) in [
        (32, ScalarKind::Int8),
        (33, ScalarKind::Int16),
        (34, ScalarKind::Int64),
        (35, ScalarKind::UInt8),
        (36, ScalarKind::UInt16),
        (37, ScalarKind::UInt32),
        (38, ScalarKind::Float32),
        (39, ScalarKind::BigInt),
        (40, ScalarKind::Unit),
    ] {
        r.graph.nodes.push(node(id, TypeShape::Scalar(kind)));
    }
    r.graph.nodes.push(node(
        41,
        TypeShape::Enum {
            identity: identity("Color", DeclarationKind::Enum),
            cases: vec![
                EnumCase {
                    name: "red".into(),
                    wire_name: "red".into(),
                    constructor_visibility: Visibility::Private,
                },
                EnumCase {
                    name: "switch".into(),
                    wire_name: "green".into(),
                    constructor_visibility: Visibility::Public,
                },
            ],
        },
    ));
    r.codecs.push(codec(41));
    r.graph.nodes.push(node(
        42,
        TypeShape::Record {
            identity: identity("Empty", DeclarationKind::Record),
            fields: vec![],
        },
    ));
    r.codecs.push(codec(42));
    let mut hostile = field("switch", 5, false);
    hostile.wire_name = "quote\"\n??/\\\0😀".into();
    r.graph.nodes.push(node(
        43,
        TypeShape::Record {
            identity: identity("Escaped", DeclarationKind::Record),
            fields: vec![hostile],
        },
    ));
    r.codecs.push(codec(43));
    r.native_exports.push(RenderExport {
        function: symbol("consume_values", DeclarationKind::Function),
        callable: TypeId(31),
        type_arguments: vec![],
        const_arguments: vec![],
        name: "consume_values".into(),
        abi: c_abi(),
    });
    append_ranges(&mut r);
    let mut options = options();
    let TypeShape::Newtype { identity, .. } = &r
        .graph
        .nodes
        .iter()
        .find(|n| n.id == TypeId(12))
        .unwrap()
        .shape
    else {
        unreachable!()
    };
    options.factories.push(CFactoryBinding {
        identity: identity.clone(),
        conversion,
        revision: 7,
    });
    (admitted(r), options)
}

pub fn append_ranges(r: &mut TypeEmissionRequest) {
    for (id, element) in [
        (44, 32),
        (45, 33),
        (46, 18),
        (47, 34),
        (48, 35),
        (49, 36),
        (50, 37),
        (51, 4),
    ] {
        r.graph
            .nodes
            .push(node(id, TypeShape::Range(TypeId(element))));
    }
    r.graph.nodes.push(node(
        52,
        TypeShape::Record {
            identity: identity("Window", DeclarationKind::Record),
            fields: vec![field("range", 50, false)],
        },
    ));
    r.graph.nodes.push(node(53, TypeShape::List(TypeId(50))));
    r.graph.nodes.push(node(
        54,
        TypeShape::Callable(Callable {
            returns: TypeId(50),
            ..callable()
        }),
    ));
}
pub fn ranges() -> TypeEmissionRequest {
    let mut r = request(vec![node(1, TypeShape::Scalar(ScalarKind::Unit))], 52);
    for (id, kind) in [
        (32, ScalarKind::Int8),
        (33, ScalarKind::Int16),
        (18, ScalarKind::Int32),
        (34, ScalarKind::Int64),
        (35, ScalarKind::UInt8),
        (36, ScalarKind::UInt16),
        (37, ScalarKind::UInt32),
        (4, ScalarKind::UInt64),
    ] {
        r.graph.nodes.push(node(id, TypeShape::Scalar(kind)));
    }
    append_ranges(&mut r);
    admitted(r)
}
