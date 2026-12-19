//! Minimal ordinary request profile for direct, prepared Library emitter H.
use super::support;
use crate::semantic::{graph::*, request::*, target_types::*, validate::*};
pub(super) fn inputs() -> (
    TypeEmissionRequest,
    TargetRenderOptionsV1,
    RenderValidationContext,
) {
    let semantics = support::revision("semantics");
    let nodes = [
        (17, ScalarKind::Bool),
        (100, ScalarKind::Unit),
        (7, ScalarKind::UInt64),
        (81, ScalarKind::String),
    ]
    .into_iter()
    .map(|(id, kind)| TypeNode {
        id: TypeId(id),
        origin: OriginId(1),
        shape: TypeShape::Scalar(kind),
        derives: vec![],
    })
    .collect();
    let request = TypeEmissionRequest {
        graph: SemanticTypeGraph {
            schema: "lwy.semantic-types".into(),
            major: 1,
            minor: 0,
            semantics: semantics.clone(),
            nodes,
            roots: vec![TypeId(17), TypeId(100), TypeId(7), TypeId(81)],
            aliases: vec![],
        },
        dialect: Dialect::Swift,
        module_names: vec![],
        native_exports: vec![],
        codecs: vec![],
        helper_contracts: vec![],
        origins: OriginTable {
            schema: "lwy.origins".into(),
            major: 1,
            minor: 0,
            snapshot: support::digest(b"synthetic Library fixture"),
            entries: vec![OriginEntry {
                id: OriginId(1),
                source: None,
                parents: vec![],
                transform: OriginTransform::Synthetic,
                symbol: None,
                instance: None,
                helper: None,
            }],
            mappings: vec![],
        },
        limits: RenderLimits {
            type_nodes: 64,
            artifact_files: 8,
            artifact_bytes: 1_000_000,
            steps: 10_000_000,
        },
    };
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
    (
        request,
        options,
        RenderValidationContext {
            semantics,
            opaque_declarations: vec![],
        },
    )
}
