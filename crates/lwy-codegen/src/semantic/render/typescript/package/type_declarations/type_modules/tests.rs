//! Checked ordinary declaration staging, without claiming a complete public route.
use super::super::super::super::representation;
use crate::semantic::render::typescript::support::test_support::*;
use crate::semantic::render::typescript::package::assembly::fragments;
use crate::semantic::render::typescript::package::core::{names, prepare};
use super::*;
use crate::semantic::{
    graph::*, request::*, symbol::*, target_resource::*, target_types::*, validate::*,
};

fn inputs() -> (
    TypeEmissionRequest,
    TargetRenderOptionsV1,
    RenderValidationContext,
) {
    let mut request = super::super::super::super::text::tests::request();
    request.limits.steps = 2_000_000;
    request.limits.artifact_bytes = 100_000;
    request.origins.entries.push(OriginEntry {
        id: OriginId(1),
        source: None,
        parents: vec![],
        transform: OriginTransform::Synthetic,
        symbol: None,
        instance: None,
        helper: None,
    });
    request.graph.nodes.push(TypeNode {
        id: TypeId(1),
        origin: OriginId(1),
        derives: vec![],
        shape: TypeShape::Scalar(ScalarKind::Bool),
    });
    request.graph.roots.push(TypeId(1));
    let first = frame().module;
    let mut alias = frame();
    alias.module.path = vec!["aliases".into()];
    alias.kind = DeclarationKind::Alias;
    alias.declaration_path = vec!["Flag".into()];
    request.graph.aliases.push(TypeAlias {
        symbol: alias.clone(),
        target: TypeId(1),
        visibility: Visibility::Public,
        origin: OriginId(1),
    });
    request.module_names = vec![
        ModuleName {
            module: first.clone(),
            target: vec!["flags".into()],
        },
        ModuleName {
            module: alias.module.clone(),
            target: vec!["aliases".into()],
        },
    ];
    let native = |entry: &str| NativePackageRef {
        identity: "@learnwy/app-core".into(),
        version: "0.1.0".into(),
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
            symbol_limit: 256,
            module_roots: vec![
                TargetModuleRootV1 {
                    module: first,
                    path: "types/flags.d.ts".into(),
                },
                TargetModuleRootV1 {
                    module: alias.module,
                    path: "types/aliases.d.ts".into(),
                },
            ],
            dependencies: vec![
                native("@learnwy/app-core/values"),
                native("@learnwy/app-core/runtime"),
                native("@learnwy/app-core/std"),
            ],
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

fn stage(
    request: &TypeEmissionRequest,
    options: &TargetRenderOptionsV1,
    validation: &RenderValidationContext,
) -> Result<(TargetTypesV1, Vec<SymbolBindingV1>), SourceTypeRenderErrorV1> {
    let probe = Continue;
    let control = crate::semantic::render_control::SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(request, &control, None)?;
    owner.unit()?;
    let before = owner.performed();
    let mut checked =
        prepare_structural_target_type_view_with_work_v1(request, options, validation, &mut owner)?;
    let mut output = prepare::ordinary(&mut checked)?;
    let ir = checked.with_checked_graph(representation::type_ir_from_graph, rejected)?;
    let bindings = checked.with_work(|work| {
        let names = names::graph_names(request, options, work)?;
        let actual = emit(request, options, &ir, &names, &mut output, work)?;
        fragments::emit_types(options, &mut output, Some(OriginId(1)), work)?;
        Ok(actual)
    })?;
    drop(ir);
    drop(checked);
    assert!(owner.performed() > before);
    Ok((output.publish(&mut owner)?, bindings))
}

#[test]
fn cross_module_alias_keeps_actual_header_export_span_and_source_identity() {
    let (request, options, validation) = inputs();
    let (types, bindings) = stage(&request, &options, &validation).unwrap();
    let alias = &types.rendered.alias_symbols[0];
    assert_eq!(alias.symbol, request.graph.aliases[0].symbol);
    assert_eq!(alias.target, TypeId(1));
    assert_eq!(alias.emitted.artifact, "types/aliases.d.ts");
    let binding = bindings
        .iter()
        .find(|binding| binding.target == alias.emitted)
        .unwrap();
    let file = types
        .rendered
        .files
        .iter()
        .find(|file| file.path == binding.target.artifact)
        .unwrap();
    let declaration =
        &file.bytes[binding.declaration_start as usize..binding.declaration_end as usize];
    assert_eq!(declaration, b"export type LAlias_S0=LType_S0;\n");
    let text = std::str::from_utf8(&file.bytes).unwrap();
    assert!(text.contains("from \"#lwy/types/flags.d.js\""));
    assert!(
        types
            .rendered
            .origins
            .mappings
            .iter()
            .any(|mapping| mapping.artifact == file.path
                && mapping.artifact_content == file.content
                && mapping.generated.start == binding.declaration_start
                && mapping.generated.end == binding.declaration_end
                && mapping.origins == [binding.origin])
    );
    let package = types
        .rendered
        .files
        .iter()
        .find(|file| file.path == "package.json")
        .unwrap();
    let manifest: serde_json::Value = serde_json::from_slice(&package.bytes).unwrap();
    assert_eq!(
        manifest["exports"]["./types/aliases"]["types"],
        "./types/aliases.d.ts"
    );
    assert!(
        manifest["exports"]["./types/aliases"]
            .get("default")
            .is_none()
    );
    if let Some(destination) = std::env::var_os("LWY_TASK55_EMIT_DECLARATIONS_PATH") {
        let destination = std::path::PathBuf::from(destination);
        for file in &types.rendered.files {
            let path = destination.join(&file.path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, &file.bytes).unwrap();
        }
    }
}

#[test]
fn ts_and_d_ts_cannot_publish_the_same_normal_export_key() {
    let (request, mut options, validation) = inputs();
    options.package.module_roots[0].path = "types/flag.ts".into();
    options.package.module_roots[1].path = "types/flag.d.ts".into();
    assert!(matches!(
        stage(&request, &options, &validation),
        Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
            code: RenderRejectCode::NameCollision,
            ..
        }))
    ));
}
