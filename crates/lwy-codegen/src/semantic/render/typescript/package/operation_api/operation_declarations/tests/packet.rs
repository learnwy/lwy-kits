//! Optional transport of the actual declaration-stage bytes, without source authority.
use crate::semantic::render::typescript::support::test_support::{package, revision};
use super::*;

pub(super) fn save(
    output: &mut crate::semantic::render::typescript::package::core::output::TypeDraft,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) {
    let Some(destination) = std::env::var_os("LWY_TASK55_EMIT_OPERATION_DECLARATIONS_PATH") else {
        return;
    };
    let native = |entry: &str| NativePackageRef {
        identity: "@learnwy/app-core".into(),
        version: "0.1.0".into(),
        content: Digest("d8a2a1e361b678a6ea383d099915f78cf85150f8e05da2a4d212cc85f9a73f9b".into()),
        public_entry: entry.into(),
        ..package()
    };
    let options = TargetRenderOptionsV1 {
        package: TargetPackagePlanV1 {
            package: package(),
            profile: ProfileId {
                id: "synthetic".into(),
                revision: revision("profile"),
            },
            module_roots: vec![],
            symbol_limit: 256,
            dependencies: vec![
                native("@learnwy/app-core/runtime"),
                native("@learnwy/app-core/values"),
            ],
        },
        bindings: vec![],
        opaque: vec![],
        layouts: vec![],
    };
    crate::semantic::render::typescript::package::assembly::fragments::emit_types(
        &options,
        output,
        None,
        owner
    )
    .unwrap();
    let destination = std::path::PathBuf::from(destination);
    for file in &output.read().rendered.files {
        let path = destination.join(&file.path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, &file.bytes).unwrap();
    }
}
