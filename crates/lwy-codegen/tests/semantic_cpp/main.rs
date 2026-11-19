#![cfg(feature = "semantic-cpp")]

mod support;

use lwy_codegen::semantic::{
    graph::*, render::cpp::*, render_control::*, request::*, symbol::*, target_types::*,
    validate::*,
};
use sha2::{Digest as _, Sha256};
use std::{fs, path::Path};

#[test]
fn exports_the_owned_clone_and_rejects_unsupported_cpp_requests() {
    let export = std::env::var_os("CPP_ORDINARY_EXPORT_DIR");
    let app_digest = if export.is_some() {
        Digest(std::env::var("CPP_ORDINARY_APP_SHA256").expect("selected installed APP C++ digest"))
    } else {
        support::digest('e')
    };
    let (mut request, options, validation) = inputs(app_digest);
    let generated = render_cpp_v1(&request, &options, &validation).expect("ordinary C++ emission");
    assert_eq!(
        generated,
        render_cpp_v1(&request, &options, &validation).unwrap()
    );

    let [clone] = generated.api.operations.as_slice() else {
        panic!("expected the public APP-backed clone operation");
    };
    assert_eq!(clone.type_id, TypeId(8));
    assert_eq!(clone.role, ValueOperationRoleV1::Clone);
    assert_eq!(clone.signature.context, TargetContextV1::Call);
    assert_eq!(
        clone.signature.parameters[0].r#type,
        TargetTypeRefV1::Graph(TypeId(8))
    );
    assert_eq!(clone.ownership, [Ownership::Borrow]);
    assert_eq!(clone.return_ownership, ReturnOwnership::Owned);
    let owner = generated
        .rendered
        .symbols
        .iter()
        .find(|s| s.key.role == SymbolRole::Type)
        .unwrap();
    for role in [MappingRole::Declaration, MappingRole::GeneratedGlue] {
        let mapping = generated
            .rendered
            .origins
            .mappings
            .iter()
            .find(|m| m.role == role)
            .unwrap();
        assert_eq!(mapping.origins, [OriginId(0)]);
        let file = generated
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
        let span = &source[mapping.generated.start as usize..mapping.generated.end as usize];
        assert!(span.contains(&clone.target.name));
    }

    let control = SourceRenderControlV1 {
        probe: &Cancel,
        max_work_between_polls: 8,
    };
    assert_eq!(
        render_cpp_with_control_v1(&request, &options, &validation, &control).unwrap_err(),
        SourceTypeRenderErrorV1::Cancelled
    );
    let mut wrong_profile = options.clone();
    wrong_profile.package.profile.id = "unselected".into();
    assert_eq!(
        render_cpp_v1(&request, &wrong_profile, &validation)
            .unwrap_err()
            .code,
        RenderRejectCode::ContractMismatch
    );
    request.limits.artifact_files = 5;
    assert_eq!(
        render_cpp_v1(&request, &options, &validation)
            .unwrap_err()
            .code,
        RenderRejectCode::Limit
    );
    request.limits.artifact_files = 20;
    request.graph.nodes[0].shape = TypeShape::Scalar(ScalarKind::String);
    assert_eq!(
        render_cpp_v1(&request, &options, &validation)
            .unwrap_err()
            .code,
        RenderRejectCode::ContractMismatch
    );

    if let Some(root) = export {
        let root = Path::new(&root);
        assert!(root.is_absolute() && root.is_dir());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(fs::metadata(root).unwrap().permissions().mode() & 0o077, 0);
        }
        for artifact in &generated.rendered.files {
            write(&root.join("generated"), &artifact.path, &artifact.bytes);
        }
        let source = include_str!("../cpp-support/consumer.cpp.in")
            .replace("@TYPE@", &owner.target.name)
            .replace("@CLONE@", &clone.target.name)
            .replace("@NS@", &clone.target.module[0]);
        let consumer = root.join("consumer");
        write(&consumer, "main.cpp", source.as_bytes());
        write(
            &consumer,
            "CMakeLists.txt",
            include_bytes!("../cpp-support/CMakeLists.txt"),
        );
    }
}

struct Cancel;

impl RenderControlProbeV1 for Cancel {
    fn poll(&self) -> RenderControlStateV1 {
        RenderControlStateV1::Cancelled
    }
}

fn write(root: &Path, path: &str, bytes: &[u8]) {
    use std::path::Component;
    assert!(
        Path::new(path)
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
    );
    let target = root.join(path);
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    fs::write(target, bytes).unwrap();
}

fn inputs(
    app_digest: Digest,
) -> (
    TypeEmissionRequest,
    TargetRenderOptionsV1,
    RenderValidationContext,
) {
    let mut request = support::request(
        vec![support::node(8, TypeShape::Scalar(ScalarKind::Bool))],
        8,
    );
    request.dialect = Dialect::Cpp;
    request.module_names[0].target = vec!["lwy_generated".into()];
    let package = |identity: &str, entry: &str, content| NativePackageRef {
        ecosystem: PackageEcosystemV1::Cmake,
        identity: identity.into(),
        version: "0.1.0".into(),
        content,
        public_entry: entry.into(),
    };
    let options = TargetRenderOptionsV1 {
        package: TargetPackagePlanV1 {
            profile: ProfileId {
                id: "cpp20-appleclang21.0.0.21000334-libcxx220106-libsystem1359-arm64-apple-macos27.0-noeh-nortti-debug".into(),
                revision: Revision {
                    component: "lwy.cpp.ordinary-profile".into(),
                    major: 1,
                    minor: 0,
                    patch: 0,
                    content: Digest(format!("{:x}", Sha256::digest(include_bytes!(
                        "../../src/semantic/render/cpp/profile.txt"
                    )))),
                },
            },
            package: package("LwyGeneratedCpp", "lwy_generated", support::digest('d')),
            module_roots: vec![TargetModuleRootV1 {
                module: support::module(),
                path: "include/lwy-generated".into(),
            }],
            dependencies: vec![package("LwyAppCpp", "LwyApp::Cpp", app_digest)],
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
