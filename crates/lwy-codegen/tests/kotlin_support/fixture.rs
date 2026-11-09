use crate::support;
use lwy_codegen::semantic::{graph::*, request::*, target_types::*, validate::*};

pub(super) fn inputs(
    core_sha256: Digest,
) -> (
    TypeEmissionRequest,
    TargetRenderOptionsV1,
    RenderValidationContext,
) {
    let mut request = support::request(
        vec![
            support::node(17, TypeShape::Scalar(ScalarKind::Unit)),
            support::node(8, TypeShape::Scalar(ScalarKind::String)),
            support::node(91, TypeShape::Nullable(TypeId(8))),
            support::node(92, TypeShape::Presence(TypeId(91))),
            support::node(93, TypeShape::Option(TypeId(92))),
            support::node(94, TypeShape::Scalar(ScalarKind::Bool)),
            support::node(95, TypeShape::List(TypeId(8))),
            support::node(96, TypeShape::Tuple(vec![TypeId(95), TypeId(94)])),
            support::node(
                97,
                TypeShape::Result {
                    ok: TypeId(96),
                    error: TypeId(8),
                },
            ),
            support::node(
                98,
                TypeShape::Outcome {
                    success: TypeId(97),
                    error: TypeId(8),
                },
            ),
            support::node(
                99,
                TypeShape::Array {
                    element: TypeId(8),
                    length: 2,
                },
            ),
            support::node(
                100,
                TypeShape::Map {
                    key: TypeId(8),
                    value: TypeId(8),
                },
            ),
            support::node(101, TypeShape::Set(TypeId(8))),
            support::node(103, TypeShape::Option(TypeId(96))),
            support::node(102, TypeShape::Option(TypeId(8))),
            support::node(
                104,
                TypeShape::Map {
                    key: TypeId(96),
                    value: TypeId(8),
                },
            ),
            support::node(105, TypeShape::Set(TypeId(96))),
            support::node(200, TypeShape::Scalar(ScalarKind::UInt64)),
        ],
        93,
    );
    request.graph.roots.extend([
        TypeId(98),
        TypeId(99),
        TypeId(100),
        TypeId(101),
        TypeId(103),
        TypeId(104),
        TypeId(105),
        TypeId(200),
    ]);
    request.limits.artifact_files = 24;
    request.dialect = Dialect::Kotlin {
        route: KotlinRoute::Jvm,
        jvm_target: Some(17),
    };
    request.module_names[0].target = vec!["lwy_fixture".into()];
    let package = |identity: &str, entry: &str, content| NativePackageRef {
        ecosystem: PackageEcosystemV1::Gradle,
        identity: identity.into(),
        version: "0.1.0".into(),
        content,
        public_entry: entry.into(),
    };
    let options = TargetRenderOptionsV1 {
        package: TargetPackagePlanV1 {
            profile: ProfileId {
                id: "kotlin-jvm17".into(),
                revision: support::revision(),
            },
            package: package(
                "learnwy:generated-fixture",
                "lwy_fixture",
                support::digest('d'),
            ),
            module_roots: vec![TargetModuleRootV1 {
                module: support::module(),
                path: "src/main/kotlin".into(),
            }],
            dependencies: vec![package(
                "learnwy:lwy-app-core",
                "learnwy.app.values",
                core_sha256,
            )],
            symbol_limit: 64,
        },
        bindings: vec![],
        opaque: vec![],
        layouts: vec![],
    };
    let validation = RenderValidationContext {
        semantics: support::revision(),
        opaque_declarations: vec![],
    };
    (request, options, validation)
}
