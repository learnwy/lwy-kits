use crate::support;
use lwy_codegen::semantic::{graph::*, request::*, target_types::*, validate::*};

pub fn inputs() -> (
    TypeEmissionRequest,
    TargetRenderOptionsV1,
    RenderValidationContext,
) {
    let mut request = support::request(
        vec![
            support::node(17, TypeShape::Scalar(ScalarKind::Bool)),
            support::node(100, TypeShape::Scalar(ScalarKind::Unit)),
            support::node(7, TypeShape::Scalar(ScalarKind::UInt64)),
            support::node(81, TypeShape::Scalar(ScalarKind::String)),
            support::node(24, TypeShape::Nullable(TypeId(81))),
            support::node(25, TypeShape::Presence(TypeId(24))),
            support::node(700, TypeShape::Scalar(ScalarKind::Json)),
            support::node(701, TypeShape::Presence(TypeId(700))),
        ],
        17,
    );
    super::nominal::append(&mut request);
    request.dialect = Dialect::Rust;
    request.graph.roots = request.graph.nodes.iter().map(|n| n.id).collect();
    request.module_names[0].target = vec!["rust_semantic_fixture".into()];
    request.limits.artifact_files = 32;
    let native = |identity: &str, entry: &str, version: &str| NativePackageRef {
        ecosystem: PackageEcosystemV1::Cargo,
        identity: identity.into(),
        public_entry: entry.into(),
        version: version.into(),
        content: support::digest('d'),
    };
    let options = TargetRenderOptionsV1 {
        package: TargetPackagePlanV1 {
            profile: ProfileId {
                id: "rust-ordinary-fixture".into(),
                revision: support::revision(),
            },
            package: native("rust-semantic-fixture", "rust_semantic_fixture", "1.0.0"),
            module_roots: vec![],
            dependencies: vec![native("lwy-app-core", "lwy_app_core", "0.1.0")],
            symbol_limit: 4096,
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
