mod fixture;
pub mod range;

use crate::support;
use lwy_codegen::semantic::{
    graph::*,
    render::kotlin::render_kotlin_v1,
    request::{Dialect, KotlinRoute},
    symbol::*,
    target_types::*,
    validate::*,
};
use sha2::{Digest as _, Sha256};
use std::{
    fs,
    path::{Component, Path},
};

pub fn run() {
    let export = std::env::var_os("KOTLIN_ORDINARY_EXPORT_DIR");
    let core_sha256 = if export.is_some() {
        let value = std::env::var("KOTLIN_ORDINARY_CORE_SHA256")
            .expect("SHA-256 of the exact APP Core input JAR");
        // lwy:count-is-behavior A SHA-256 digest has exactly 64 hexadecimal digits.
        assert_eq!(value.len(), 64);
        assert!(
            value
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        );
        Digest(value)
    } else {
        support::digest('e')
    };
    let (mut request, options, validation) = fixture::inputs(core_sha256);
    let rendered =
        render_kotlin_v1(&request, &options, &validation).expect("ordinary Kotlin emission");
    assert_eq!(
        rendered,
        render_kotlin_v1(&request, &options, &validation).unwrap()
    );
    for mapping in &rendered.rendered.origins.mappings {
        let file = rendered
            .rendered
            .files
            .iter()
            .find(|f| f.path == mapping.artifact)
            .unwrap();
        assert_eq!(
            mapping.artifact_content.0,
            format!("{:x}", Sha256::digest(&file.bytes))
        );
        let source = std::str::from_utf8(&file.bytes).unwrap();
        assert!(
            !source[mapping.generated.start as usize..mapping.generated.end as usize]
                .trim()
                .is_empty()
        );
    }
    let nested_make = rendered
        .api
        .operations
        .iter()
        .find(|op| op.type_id == TypeId(93) && op.role == ValueOperationRoleV1::Make)
        .unwrap();
    assert_eq!(
        nested_make.signature.parameters[0].r#type,
        TargetTypeRefV1::Graph(TypeId(92))
    );
    assert_eq!(nested_make.ownership, [Ownership::Borrow]);
    assert_eq!(nested_make.return_ownership, ReturnOwnership::Owned);
    let nested_file = rendered
        .rendered
        .files
        .iter()
        .find(|file| file.path == nested_make.target.artifact)
        .unwrap();
    assert!(rendered.rendered.origins.mappings.iter().any(|mapping| {
        mapping.artifact == nested_file.path
            && std::str::from_utf8(
                &nested_file.bytes
                    [mapping.generated.start as usize..mapping.generated.end as usize],
            )
            .unwrap()
            .starts_with(&format!("public fun {}(", nested_make.target.name))
    }));

    let aggregate_get = rendered
        .api
        .operations
        .iter()
        .find(|op| {
            op.type_id == TypeId(104)
                && op.role == ValueOperationRoleV1::Project
                && op.member.as_deref() == Some("get")
        })
        .expect("generated aggregate Map lookup");
    assert_eq!(
        aggregate_get.signature.returns,
        TargetTypeRefV1::Graph(TypeId(102))
    );
    assert_eq!(aggregate_get.return_ownership, ReturnOwnership::Owned);
    request
        .graph
        .nodes
        .push(support::node(201, TypeShape::List(TypeId(200))));
    request.graph.roots.push(TypeId(201));
    assert_eq!(
        render_kotlin_v1(&request, &options, &validation)
            .unwrap_err()
            .code,
        RenderRejectCode::ContractMismatch
    );
    request.graph.nodes.pop();
    request.graph.roots.pop();
    request
        .graph
        .nodes
        .push(support::node(202, TypeShape::Set(TypeId(200))));
    request.graph.roots.push(TypeId(202));
    let rejected = render_kotlin_v1(&request, &options, &validation).unwrap_err();
    assert_eq!(rejected.code, RenderRejectCode::ContractMismatch);
    assert!(
        rejected.diagnostics[0]
            .message
            .contains("APP Eq/Hash witness")
    );
    request.graph.nodes.pop();
    request.graph.roots.pop();
    request
        .graph
        .nodes
        .push(support::node(203, TypeShape::Set(TypeId(99))));
    request.graph.roots.push(TypeId(203));
    let rejected = render_kotlin_v1(&request, &options, &validation).unwrap_err();
    assert_eq!(rejected.code, RenderRejectCode::ContractMismatch);
    assert!(
        rejected.diagnostics[0]
            .message
            .contains("APP Eq/Hash witness")
    );
    request.graph.nodes.pop();
    request.graph.roots.pop();
    request.dialect = Dialect::Kotlin {
        route: KotlinRoute::Android,
        jvm_target: Some(17),
    };
    assert_eq!(
        render_kotlin_v1(&request, &options, &validation)
            .unwrap_err()
            .code,
        RenderRejectCode::ContractMismatch
    );

    if let Some(root) = export {
        export_consumer(Path::new(&root), &rendered);
    }
}

fn export_consumer(root: &Path, types: &TargetTypesV1) {
    assert!(root.is_absolute() && root.is_dir());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(fs::metadata(root).unwrap().permissions().mode() & 0o077, 0);
    }
    for artifact in &types.rendered.files {
        write(&root.join("generated"), &artifact.path, &artifact.bytes);
    }
    let operation = |id, role| {
        &types
            .api
            .operations
            .iter()
            .find(|op| op.type_id == TypeId(id) && op.role == role)
            .expect("returned operation symbol")
            .target
            .name
    };
    let member = |id, role, member| {
        &types
            .api
            .operations
            .iter()
            .find(|op| {
                op.type_id == TypeId(id) && op.role == role && op.member.as_deref() == Some(member)
            })
            .expect("returned member symbol")
            .target
            .name
    };
    let release = ValueOperationRoleV1::Release;
    let make = ValueOperationRoleV1::Make;
    let empty = ValueOperationRoleV1::CaseMake;
    let type_name = |id| {
        &types
            .rendered
            .symbols
            .iter()
            .find(|symbol| symbol.key.ty == TypeId(id) && symbol.key.role == SymbolRole::Type)
            .expect("returned type symbol")
            .target
            .name
    };
    let substitutions = [
        ("pkg", &types.rendered.symbols[0].target.module[0]),
        ("text_release", operation(8, release)),
        ("nullable_value", operation(91, make)),
        ("nullable_null", operation(91, empty)),
        ("nullable_release", operation(91, release)),
        ("presence_present", operation(92, make)),
        ("presence_absent", operation(92, empty)),
        ("presence_release", operation(92, release)),
        ("option_some", operation(93, make)),
        ("option_none", operation(93, empty)),
        ("option_clone", operation(93, ValueOperationRoleV1::Clone)),
        ("option_release", operation(93, release)),
        ("nullable_type", type_name(91)),
        ("presence_type", type_name(92)),
        ("list_make", operation(95, make)),
        (
            "list_append",
            member(95, ValueOperationRoleV1::Update, "append"),
        ),
        ("list_at", member(95, ValueOperationRoleV1::Project, "at")),
        ("list_release", operation(95, release)),
        ("tuple_make", operation(96, make)),
        (
            "tuple_first",
            member(96, ValueOperationRoleV1::Project, "first"),
        ),
        (
            "tuple_second",
            member(96, ValueOperationRoleV1::Project, "second"),
        ),
        ("tuple_release", operation(96, release)),
        ("result_ok", member(97, empty, "ok")),
        ("result_error", member(97, empty, "err")),
        ("result_release", operation(97, release)),
        ("outcome_success", member(98, empty, "success")),
        ("outcome_failure", member(98, empty, "failure")),
        ("outcome_denied", member(98, empty, "denied")),
        ("outcome_cancelled", member(98, empty, "cancelled")),
        ("outcome_deadline", member(98, empty, "deadline")),
        ("outcome_unavailable", member(98, empty, "unavailable")),
        ("outcome_release", operation(98, release)),
        ("array_make", operation(99, make)),
        ("array_at", member(99, ValueOperationRoleV1::Project, "at")),
        ("array_clone", operation(99, ValueOperationRoleV1::Clone)),
        ("array_release", operation(99, release)),
        ("map_make", operation(100, make)),
        ("map_get", member(100, ValueOperationRoleV1::Project, "get")),
        ("lookup_release", operation(102, release)),
        ("map_put", member(100, ValueOperationRoleV1::Update, "put")),
        (
            "map_remove",
            member(100, ValueOperationRoleV1::Update, "remove"),
        ),
        (
            "map_contains",
            member(100, ValueOperationRoleV1::Project, "contains"),
        ),
        (
            "map_key_at",
            member(100, ValueOperationRoleV1::Project, "keyAt"),
        ),
        ("map_release", operation(100, release)),
        ("set_make", operation(101, make)),
        (
            "set_insert",
            member(101, ValueOperationRoleV1::Update, "insert"),
        ),
        (
            "set_remove",
            member(101, ValueOperationRoleV1::Update, "remove"),
        ),
        (
            "set_contains",
            member(101, ValueOperationRoleV1::Project, "contains"),
        ),
        ("set_at", member(101, ValueOperationRoleV1::Project, "at")),
        ("set_release", operation(101, release)),
        ("tuple_type", type_name(96)),
        ("aggregate_map_make", operation(104, make)),
        (
            "aggregate_map_put",
            member(104, ValueOperationRoleV1::Update, "put"),
        ),
        (
            "aggregate_map_get",
            member(104, ValueOperationRoleV1::Project, "get"),
        ),
        (
            "aggregate_map_key_at",
            member(104, ValueOperationRoleV1::Project, "keyAt"),
        ),
        ("aggregate_map_release", operation(104, release)),
        ("aggregate_set_make", operation(105, make)),
        (
            "aggregate_set_insert",
            member(105, ValueOperationRoleV1::Update, "insert"),
        ),
        (
            "aggregate_set_contains",
            member(105, ValueOperationRoleV1::Project, "contains"),
        ),
        ("aggregate_set_release", operation(105, release)),
        ("uint64_type", type_name(200)),
    ];
    let source = substitutions.iter().fold(
        include_str!("consumer/src/main/kotlin/consumer/main.kt.in").to_owned(),
        |source, (key, value)| source.replace(&format!("{{{{{key}}}}}"), value),
    );
    assert!(!source.contains("{{"));
    let consumer = root.join("consumer");
    write(
        &consumer,
        "src/main/kotlin/consumer/main.kt",
        source.as_bytes(),
    );
    write(
        &consumer,
        "build.gradle.kts",
        include_bytes!("consumer/build.gradle.kts"),
    );
    write(
        &consumer,
        "settings.gradle.kts",
        include_bytes!("consumer/settings.gradle.kts"),
    );
    write(
        &consumer,
        "gradle.properties",
        include_bytes!("../../../src/semantic/render/kotlin/gradle.properties.in"),
    );
}

fn write(root: &Path, path: &str, bytes: &[u8]) {
    assert!(
        Path::new(path)
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
    );
    let target = root.join(path);
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    fs::write(target, bytes).unwrap();
}
