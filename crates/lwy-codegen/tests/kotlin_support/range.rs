mod debug_fixture;
mod facts;

use crate::support;
use lwy_codegen::semantic::{
    graph::*, range_protocol::*, render::kotlin::*, request::*,
    target_resource::validate_range_request_v1, target_types::*,
};
use std::path::Path;

const KINDS: [ScalarKind; 8] = [
    ScalarKind::Int8,
    ScalarKind::Int16,
    ScalarKind::Int32,
    ScalarKind::Int64,
    ScalarKind::UInt8,
    ScalarKind::UInt16,
    ScalarKind::UInt32,
    ScalarKind::UInt64,
];

fn named(symbol: &RenderSymbolId, args: Vec<DeclArgument>) -> DeclType {
    DeclType::Named {
        symbol: symbol.clone(),
        args,
    }
}

fn conversion(parameter: DeclType, payload: DeclType, error: &str) -> DeclSignature {
    let mut signature = support::signature();
    signature.parameters.push(ParameterDecl {
        name: "p0".into(),
        ty: parameter,
        ownership: Ownership::Value,
    });
    signature.returns = named(
        &support::symbol("Result", DeclarationKind::BuiltinType),
        vec![
            DeclArgument::Type(payload),
            DeclArgument::Type(named(
                &support::symbol(error, DeclarationKind::Enum),
                vec![],
            )),
        ],
    );
    signature
}

fn wire_field(name: &str, ty: TypeId) -> RenderedField {
    RenderedField {
        name: name.into(),
        wire_name: name.into(),
        ty,
        optional: false,
        visibility: Visibility::Private,
        origin: OriginId(0),
    }
}

pub fn run() {
    let root = std::env::var_os("KOTLIN_ORDINARY_EXPORT_DIR");
    let digest = if root.is_some() {
        Digest(std::env::var("KOTLIN_ORDINARY_CORE_SHA256").expect("exact staged APP digest"))
    } else {
        Digest("5a5d440836d84d58bf20edeba31cda289b4b26afd36fd6501d21a8cae81a7b4d".into())
    };
    let (mut request, mut options, mut validation) = super::fixture::inputs(digest);
    let facts = facts::read();
    request.graph.semantics = facts.semantics.clone();
    validation.semantics = facts.semantics.clone();
    let decl = &facts.range;
    let integers: Vec<_> = KINDS
        .into_iter()
        .map(|kind| RangeIntegerDeclarationV1 {
            kind,
            declaration: facts
                .integers
                .iter()
                .find(|(name, _)| *name == format!("{kind:?}"))
                .expect("captured integer declaration")
                .1
                .clone(),
        })
        .collect();
    request.graph.nodes = vec![
        support::node(20, TypeShape::Scalar(ScalarKind::Bool)),
        support::node(21, TypeShape::Scalar(ScalarKind::String)),
        support::node(22, TypeShape::Scalar(ScalarKind::Unit)),
    ];
    request.graph.roots.clear();
    let in_range_module = |name: &str, kind| RenderSymbolId {
        declaration_path: vec![name.into()],
        kind,
        ..decl.clone()
    };
    let mut approved = Vec::new();
    for (index, integer) in integers.iter().enumerate() {
        let i = index as u32;
        let integer_id = TypeId(i + 1);
        let range_id = TypeId(i + 30);
        let wire_id = TypeId(i + 40);
        let label = format!("{:?}", integer.kind);
        let wire_decl = in_range_module(&format!("RangeWire{label}V1"), DeclarationKind::Record);
        let wire_type = named(&wire_decl, vec![]);
        let range_type = named(
            &decl,
            vec![DeclArgument::Type(named(&integer.declaration, vec![]))],
        );
        request
            .graph
            .nodes
            .push(support::node(integer_id.0, TypeShape::Scalar(integer.kind)));
        request.graph.nodes.push(support::node(
            wire_id.0,
            TypeShape::Record {
                identity: ConcreteTypeIdentity {
                    declaration: wire_decl,
                    type_arguments: vec![],
                    const_arguments: vec![],
                    argument_order: vec![],
                },
                fields: vec![
                    wire_field("first", integer_id),
                    wire_field("count", TypeId(8)),
                    wire_field("descending", TypeId(20)),
                    wire_field("magnitude", TypeId(8)),
                ],
            },
        ));
        let mut node = support::node(range_id.0, TypeShape::Range(integer_id));
        node.derives = ["Eq"]
            .into_iter()
            .map(|protocol| Derive {
                protocol: protocol.into(),
                codec_profile: None,
            })
            .collect();
        request.graph.nodes.push(node);
        request.graph.roots.push(range_id);
        approved.push(RangeProtocolBindingV1 {
            range: range_id,
            integer: integer_id,
            wire: wire_id,
            identity: ConcreteTypeIdentity {
                declaration: decl.clone(),
                type_arguments: vec![integer_id],
                const_arguments: vec![],
                argument_order: vec![NominalArgumentV1::Type],
            },
            to_wire: in_range_module(&format!("toWire{label}"), DeclarationKind::Function),
            from_wire: in_range_module(&format!("fromWire{label}"), DeclarationKind::Function),
            to_wire_signature: conversion(range_type.clone(), wire_type.clone(), "EncodeError"),
            from_wire_signature: conversion(wire_type, range_type, "DecodeError"),
            contract: support::revision(),
            factory_revision: 1,
            helpers: vec![],
        });
    }
    request.graph.nodes.extend([
        support::node(50, TypeShape::Option(TypeId(33))),
        support::node(51, TypeShape::List(TypeId(33))),
        support::node(52, TypeShape::Tuple(vec![TypeId(33), TypeId(20)])),
    ]);
    request
        .graph
        .roots
        .extend([TypeId(50), TypeId(51), TypeId(52)]);
    request.limits.artifact_files = 32;
    request.module_names[0].module = decl.module.clone();
    options.package.module_roots[0].module = decl.module.clone();
    request.module_names[0].target = vec!["lwy_range_fixture".into()];
    options.package.package.public_entry = "lwy_range_fixture".into();

    let context = RangeValidationContextV1 {
        validation: &validation,
        range_declaration: decl,
        integer_declarations: &integers,
        approved_bindings: &approved,
    };
    assert!(render_kotlin_v1(&request, &options, &validation).is_err());
    let validated =
        validate_range_request_v1(&request, &context).expect("actual structural Range attachment");
    let emitted = render_kotlin_range_v1(&validated, &options).expect("Kotlin Range emission");
    assert!(
        emitted
            .rendered
            .symbols
            .iter()
            .all(|symbol| !approved.iter().any(|binding| binding.wire == symbol.key.ty))
    );
    for op in &emitted.api.operations {
        if op.role == ValueOperationRoleV1::Equal {
            assert_eq!(op.signature.context, TargetContextV1::Call);
            assert_eq!(op.signature.returns, TargetTypeRefV1::Graph(TypeId(20)));
        }
    }
    assert!(
        emitted
            .api
            .operations
            .iter()
            .all(|op| op.role != ValueOperationRoleV1::Debug)
    );
    let debug = debug_fixture::run(&request, &options, &context, &facts);
    let mut unsupported = request.clone();
    unsupported
        .graph
        .nodes
        .push(support::node(53, TypeShape::List(TypeId(50))));
    unsupported.graph.roots.push(TypeId(53));
    let nested = validate_range_request_v1(&unsupported, &context).expect("valid source nesting");
    let rejected = render_kotlin_range_v1(&nested, &options).unwrap_err();
    assert!(
        rejected.diagnostics[0]
            .message
            .contains("exact public APP witness")
    );
    if let Some(root) = root {
        export(Path::new(&root), &debug);
    }
}

fn export(root: &Path, types: &TargetTypesV1) {
    assert!(root.is_absolute() && root.is_dir());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(root).unwrap().permissions().mode() & 0o077,
            0
        );
    }
    for file in &types.rendered.files {
        super::write(&root.join("generated"), &file.path, &file.bytes);
    }
    let mut source = include_str!("range/main.kt.in").to_owned();
    let package = &types.rendered.symbols[0].target.module[0];
    source = source.replace("{{package}}", package);
    for (i, kind) in KINDS.into_iter().enumerate() {
        let id = TypeId(i as u32 + 30);
        for (key, role, member) in [
            ("make", ValueOperationRoleV1::Make, None),
            ("count", ValueOperationRoleV1::Project, Some("count")),
            ("at", ValueOperationRoleV1::Project, Some("at")),
            ("reverse", ValueOperationRoleV1::Update, Some("reverse")),
            ("equal", ValueOperationRoleV1::Equal, Some("equal")),
        ] {
            let operation = types
                .api
                .operations
                .iter()
                .find(|op| op.type_id == id && op.role == role && op.member.as_deref() == member)
                .expect("returned typed Range operation");
            source = source.replace(&format!("{{{{{kind:?}_{key}}}}}"), &operation.target.name);
        }
    }
    use ValueOperationRoleV1::{CaseMake, Clone, Make, Project, Release, Update};
    for (key, id, role, member) in [
        ("option_make", 50, Make, None),
        ("option_empty", 50, CaseMake, Some("None")),
        ("option_clone", 50, Clone, None),
        ("option_release", 50, Release, None),
        ("list_make", 51, Make, None),
        ("list_append", 51, Update, Some("append")),
        ("list_at", 51, Project, Some("at")),
        ("list_release", 51, Release, None),
        ("tuple_make", 52, Make, None),
        ("tuple_first", 52, Project, Some("first")),
        ("tuple_second", 52, Project, Some("second")),
        ("tuple_release", 52, Release, None),
    ] {
        let operation = types
            .api
            .operations
            .iter()
            .find(|op| {
                op.type_id == TypeId(id) && op.role == role && op.member.as_deref() == member
            })
            .expect("returned Range aggregate operation");
        source = source.replace(&format!("{{{{{key}}}}}"), &operation.target.name);
    }
    for (placeholder, id, role) in [
        ("debug", 33, ValueOperationRoleV1::Debug),
        ("limits_make", 60, Make),
        ("debug_release", 62, Release),
        ("text_release", 21, Release),
    ] {
        let op = types
            .api
            .operations
            .iter()
            .find(|op| op.type_id == TypeId(id) && op.role == role)
            .unwrap();
        let qualified = format!("{}.{}", op.target.module.join("."), op.target.name);
        source = source.replace(&format!("{{{{{placeholder}}}}}"), &qualified);
    }
    assert!(!source.contains("{{"));
    super::write(
        &root.join("consumer"),
        "src/main/kotlin/consumer/main.kt",
        source.as_bytes(),
    );
}
