use lwy_codegen::semantic::{graph::*, render::rust::render_rust_v1, symbol::*, target_types::*};
use sha2::{Digest as _, Sha256};
use std::{
    fs,
    path::{Component, Path},
};

fn name(types: &TargetTypesV1, id: u32, role: SymbolRole, member: Option<&str>) -> String {
    types
        .rendered
        .symbols
        .iter()
        .find(|s| s.key.ty == TypeId(id) && s.key.role == role && s.key.member.as_deref() == member)
        .expect("required actual returned symbol")
        .target
        .name
        .clone()
}
fn operation(types: &TargetTypesV1, id: u32, role: ValueOperationRoleV1, member: &str) -> String {
    types
        .api
        .operations
        .iter()
        .find(|op| {
            op.type_id == TypeId(id) && op.role == role && op.member.as_deref() == Some(member)
        })
        .expect("required actual returned operation")
        .target
        .name
        .clone()
}
pub fn run() {
    let (r, o, v) = super::fixture::inputs();
    let types = render_rust_v1(&r, &o, &v).expect("real public Graph export");
    for f in &types.rendered.files {
        assert!(!f.bytes.is_empty());
        assert_eq!(f.content.0, format!("{:x}", Sha256::digest(&f.bytes)));
        assert!(
            Path::new(&f.path)
                .components()
                .all(|c| matches!(c, Component::Normal(_)))
        );
    }
    for map in &types.rendered.origins.mappings {
        let file = types
            .rendered
            .files
            .iter()
            .find(|f| f.path == map.artifact)
            .expect("mapped actual artifact");
        assert_eq!(map.artifact_content, file.content);
        let text = std::str::from_utf8(&file.bytes).unwrap();
        assert!(
            map.generated.start < map.generated.end && map.generated.end <= file.bytes.len() as u64
        );
        assert!(
            text.is_char_boundary(map.generated.start as usize)
                && text.is_char_boundary(map.generated.end as usize)
        );
        assert!(
            map.origins
                .iter()
                .all(|id| types.rendered.origins.entries.iter().any(|e| e.id == *id))
        );
    }
    let substitutions = [
        (
            "patch_update",
            operation(&types, 400, ValueOperationRoleV1::Update, "count"),
        ),
        ("tree_type", name(&types, 410, SymbolRole::Type, None)),
        ("patch_type", name(&types, 400, SymbolRole::Type, None)),
        ("enum_type", name(&types, 420, SymbolRole::Type, None)),
        ("hidden_type", name(&types, 430, SymbolRole::Type, None)),
        ("list_type", name(&types, 411, SymbolRole::Type, None)),
        (
            "leaf_ctor",
            name(&types, 410, SymbolRole::Constructor, Some("leaf")),
        ),
        (
            "branch_ctor",
            name(&types, 410, SymbolRole::Constructor, Some("branch")),
        ),
        (
            "patch_ctor",
            name(&types, 400, SymbolRole::Constructor, None),
        ),
        (
            "composed_ctor",
            name(&types, 420, SymbolRole::Constructor, Some("composed")),
        ),
        (
            "decomposed_ctor",
            name(&types, 420, SymbolRole::Constructor, Some("decomposed")),
        ),
        (
            "leaf_value",
            operation(&types, 410, ValueOperationRoleV1::Project, "leaf.value"),
        ),
        (
            "child",
            operation(
                &types,
                410,
                ValueOperationRoleV1::Project,
                "branch.children.at",
            ),
        ),
        (
            "branch_match",
            operation(&types, 410, ValueOperationRoleV1::MatchView, "branch"),
        ),
        (
            "patch_count",
            operation(&types, 400, ValueOperationRoleV1::Project, "count"),
        ),
        (
            "patch_name",
            operation(&types, 400, ValueOperationRoleV1::Project, "name"),
        ),
        (
            "patch_payload",
            operation(&types, 400, ValueOperationRoleV1::Project, "payload"),
        ),
        ("tree_clone", name(&types, 410, SymbolRole::Clone, None)),
    ];
    let Some(root) = std::env::var_os("RUST_ORDINARY_EXPORT_DIR") else {
        return;
    };
    let root = Path::new(&root);
    assert!(root.is_absolute());
    assert!(
        root.is_dir(),
        "campaign owner creates the private export root first"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            fs::metadata(root).unwrap().permissions().mode() & 0o077,
            0,
            "export root must be private"
        );
    }
    let core = std::env::var("RUST_ORDINARY_APP_ROOT")
        .expect("qualified fixture binds actual APP worktree");
    assert!(Path::new(&core).is_absolute() && !core.chars().any(char::is_control));
    for artifact in &types.rendered.files {
        write(
            root,
            &format!("generated/{}", artifact.path),
            &artifact.bytes,
        );
    }
    let manifest = include_str!("consumer/cargo.toml.in")
        .replace("{{app_path}}", &serde_json::to_string(&core).unwrap());
    write(root, "consumer/Cargo.toml", manifest.as_bytes());
    for (path, template) in [
        ("consumer/src/main.rs", include_str!("consumer/main.rs.in")),
        (
            "consumer/src/expectation.rs",
            include_str!("consumer/expectation.rs.in"),
        ),
        (
            "consumer/src/bin/raw_core.rs",
            include_str!("consumer/raw_core.rs.in"),
        ),
        (
            "consumer/src/bin/private_constructor.rs",
            include_str!("consumer/private_constructor.rs.in"),
        ),
        (
            "consumer/src/bin/context_escape.rs",
            include_str!("consumer/context_escape.rs.in"),
        ),
    ] {
        let source = substitutions
            .iter()
            .fold(template.to_owned(), |text, (key, value)| {
                text.replace(&format!("{{{{{key}}}}}"), value)
            });
        assert!(!source.contains("{{"), "unresolved consumer binding");
        write(root, path, source.as_bytes());
    }
}
fn write(root: &Path, path: &str, bytes: &[u8]) {
    let target = root.join(path);
    let mut dirs = fs::DirBuilder::new();
    dirs.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        dirs.mode(0o700);
    }
    dirs.create(target.parent().unwrap()).unwrap();
    fs::write(&target, bytes).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(target, fs::Permissions::from_mode(0o600)).unwrap();
    }
}
