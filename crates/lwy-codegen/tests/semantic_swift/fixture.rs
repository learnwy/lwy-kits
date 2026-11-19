use crate::support;
use lwy_codegen::semantic::{graph::*, request::*, symbol::*, target_types::*, validate::*};

pub fn inputs() -> (
    TypeEmissionRequest,
    TargetRenderOptionsV1,
    RenderValidationContext,
) {
    let (mut request, _, _) = support::fixture(None);
    request.dialect = Dialect::Swift;
    for (id, shape) in [
        (100, TypeShape::Scalar(ScalarKind::Unit)),
        (7, TypeShape::Scalar(ScalarKind::UInt64)),
        (81, TypeShape::Scalar(ScalarKind::String)),
        (19, TypeShape::List(TypeId(81))),
        (23, TypeShape::Option(TypeId(7))),
        (24, TypeShape::Nullable(TypeId(81))),
        (25, TypeShape::Presence(TypeId(24))),
        (
            26,
            TypeShape::Result {
                ok: TypeId(7),
                error: TypeId(81),
            },
        ),
        (
            27,
            TypeShape::Outcome {
                success: TypeId(7),
                error: TypeId(81),
            },
        ),
        (28, TypeShape::Tuple(vec![TypeId(81), TypeId(7)])),
        (201, TypeShape::Scalar(ScalarKind::Int8)),
        (202, TypeShape::Scalar(ScalarKind::Int16)),
        (203, TypeShape::Scalar(ScalarKind::Int32)),
        (204, TypeShape::Scalar(ScalarKind::Int64)),
        (205, TypeShape::Scalar(ScalarKind::UInt8)),
        (206, TypeShape::Scalar(ScalarKind::UInt16)),
        (207, TypeShape::Scalar(ScalarKind::UInt32)),
        (301, TypeShape::Range(TypeId(201))),
        (302, TypeShape::Range(TypeId(202))),
        (303, TypeShape::Range(TypeId(203))),
        (304, TypeShape::Range(TypeId(204))),
        (305, TypeShape::Range(TypeId(205))),
        (306, TypeShape::Range(TypeId(206))),
        (307, TypeShape::Range(TypeId(207))),
        (308, TypeShape::Range(TypeId(7))),
    ] {
        let derives = if id == 7 || id == 81 {
            vec![Derive {
                protocol: "Eq".into(),
                codec_profile: None,
            }]
        } else {
            vec![]
        };
        request.graph.nodes.push(TypeNode {
            id: TypeId(id),
            origin: OriginId(1),
            shape,
            derives,
        });
        request.graph.roots.push(TypeId(id));
    }
    let options = TargetRenderOptionsV1 {
        package: TargetPackagePlanV1 {
            profile: ProfileId {
                id: "swift-structural-fixture".into(),
                revision: support::revision("profile"),
            },
            package: NativePackageRef {
                ecosystem: PackageEcosystemV1::Swiftpm,
                identity: "swift-semantic-fixture".into(),
                version: "1.0.0".into(),
                content: support::digest(b"synthetic generated package selection"),
                public_entry: "SwiftSemanticFixture".into(),
            },
            module_roots: vec![],
            dependencies: vec![NativePackageRef {
                ecosystem: PackageEcosystemV1::Swiftpm,
                identity: "lwy.app".into(),
                version: "1.0.0".into(),
                content: support::digest(
                    b"synthetic APP selection; consumer root binds actual source",
                ),
                public_entry: "LwyAppCore".into(),
            }],
            symbol_limit: 16_384,
        },
        bindings: vec![],
        opaque: vec![],
        layouts: vec![],
    };
    let validation = RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    (request, options, validation)
}

fn symbol(types: &TargetTypesV1, id: u32, role: SymbolRole) -> &str {
    &types
        .rendered
        .symbols
        .iter()
        .find(|symbol| {
            symbol.key
                == SymbolKey {
                    ty: TypeId(id),
                    role,
                    member: None,
                }
        })
        .unwrap()
        .target
        .name
}
fn equal(types: &TargetTypesV1, id: u32) -> &str {
    &types
        .api
        .operations
        .iter()
        .find(|operation| {
            operation.type_id == TypeId(id) && operation.role == ValueOperationRoleV1::Equal
        })
        .unwrap()
        .target
        .name
}

// This optional process-edge export is used only by the explicitly released
// task81 consumer batch. Unit runs do not write a fixture or start a compiler.
pub fn export_if_selected(types: &TargetTypesV1) {
    let Some(destination) = std::env::var_os("LWY_SWIFT_FIXTURE_OUT") else {
        return;
    };
    let destination = std::path::PathBuf::from(destination);
    assert!(
        destination.is_absolute(),
        "explicit private fixture destination"
    );
    for file in &types.rendered.files {
        let path = destination.join("generated").join(&file.path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, &file.bytes).unwrap();
    }
    let mut consumer = include_str!("Consumer.swift.in").to_owned();
    for (tag, id, role) in [
        ("STRING_TYPE", 81, SymbolRole::Type),
        ("STRING_CLONE", 81, SymbolRole::Clone),
        ("STRING_RELEASE", 81, SymbolRole::Release),
        ("U64_TYPE", 7, SymbolRole::Type),
        ("LIST_TYPE", 19, SymbolRole::Type),
        ("LIST_CLONE", 19, SymbolRole::Clone),
        ("LIST_RELEASE", 19, SymbolRole::Release),
        ("NULLABLE_TYPE", 24, SymbolRole::Type),
        ("PRESENCE_TYPE", 25, SymbolRole::Type),
        ("PRESENCE_CLONE", 25, SymbolRole::Clone),
        ("PRESENCE_RELEASE", 25, SymbolRole::Release),
        ("RESULT_TYPE", 26, SymbolRole::Type),
        ("RESULT_CLONE", 26, SymbolRole::Clone),
        ("RESULT_RELEASE", 26, SymbolRole::Release),
        ("OUTCOME_TYPE", 27, SymbolRole::Type),
        ("OUTCOME_CLONE", 27, SymbolRole::Clone),
        ("OUTCOME_RELEASE", 27, SymbolRole::Release),
        ("PAIR_TYPE", 28, SymbolRole::Type),
        ("PAIR_CLONE", 28, SymbolRole::Clone),
        ("PAIR_RELEASE", 28, SymbolRole::Release),
        ("RANGE_I8_TYPE", 301, SymbolRole::Type),
        ("RANGE_I16_TYPE", 302, SymbolRole::Type),
        ("RANGE_I32_TYPE", 303, SymbolRole::Type),
        ("RANGE_I64_TYPE", 304, SymbolRole::Type),
        ("RANGE_U8_TYPE", 305, SymbolRole::Type),
        ("RANGE_U16_TYPE", 306, SymbolRole::Type),
        ("RANGE_U32_TYPE", 307, SymbolRole::Type),
        ("RANGE_U64_TYPE", 308, SymbolRole::Type),
    ] {
        consumer = consumer.replace(&format!("@{tag}@"), symbol(types, id, role));
    }
    consumer = consumer.replace("@STRING_EQUAL@", equal(types, 81));
    assert!(
        !["_TYPE@", "_CLONE@", "_RELEASE@", "_EQUAL@"]
            .iter()
            .any(|tag| consumer.contains(tag)),
        "every actual generated symbol was substituted"
    );
    let sources = destination.join("consumer/Sources/Consumer");
    std::fs::create_dir_all(&sources).unwrap();
    std::fs::write(sources.join("Consumer.swift"), consumer).unwrap();
    std::fs::write(
        destination.join("consumer/Package.swift"),
        include_str!("Package.swift.in"),
    )
    .unwrap();
}
