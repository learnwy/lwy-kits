//! Synthetic H metadata drives the real public emitter; it is never Source G.
use crate::semantic::render::typescript::driver::route::generated::*;
use crate::semantic::render::typescript::support::test_support::*;
use crate::semantic::{
    graph::*, render_control::*, request::*, target_binding_plan::*, target_resource::*,
    target_types::*, validate::*,
};
use std::cell::Cell;

struct Empty;
impl TargetArtifactBytesV1 for Empty {
    fn get(&self, _: &str) -> Option<&[u8]> {
        None
    }
}
fn fixture(
    run: impl FnOnce(
        &TypeEmissionRequest,
        &TargetGeneratedBoundRenderOptionsV1<'_>,
        &RenderValidationContext,
    ),
) {
    let mut request = crate::semantic::render::typescript::text::tests::request();
    request.limits.steps = 20_000_000;
    request.limits.artifact_files = 20;
    request.limits.artifact_bytes = 1_000_000;
    let symbol = frame();
    request.module_names.push(ModuleName {
        module: symbol.module.clone(),
        target: vec!["generated".into()],
    });
    request.origins.entries.push(OriginEntry {
        id: OriginId(1),
        source: Some(SourceOrigin {
            file: FileId {
                package: symbol.module.package.clone(),
                path: "fixture.lwy".into(),
            },
            revision: SourceRevision {
                content: Digest("4".repeat(64)),
                host_sequence: 1,
                editor_version: None,
            },
            range: ByteRange { start: 0, end: 1 },
        }),
        parents: vec![],
        transform: OriginTransform::Source,
        symbol: None,
        instance: None,
        helper: None,
    });
    let native = |entry: &str| NativePackageRef {
        identity: "@learnwy/app-core".into(),
        version: "0.1.0".into(),
        content: Digest("d8a2a1e361b678a6ea383d099915f78cf85150f8e05da2a4d212cc85f9a73f9b".into()),
        public_entry: entry.into(),
        ..package()
    };
    let structural = TargetRenderOptionsV1 {
        package: TargetPackagePlanV1 {
            profile: ProfileId {
                id: "synthetic".into(),
                revision: revision("profile"),
            },
            package: package(),
            module_roots: vec![TargetModuleRootV1 {
                module: symbol.module.clone(),
                path: "generated.ts".into(),
            }],
            dependencies: vec![
                native("@learnwy/app-core/runtime"),
                native("@learnwy/app-core/values"),
                native("@learnwy/app-core/std"),
            ],
            symbol_limit: 1000,
        },
        bindings: vec![],
        opaque: vec![],
        layouts: vec![],
    };
    let binding = TargetRequestBindingV1 {
        request: RequestInstanceV1 {
            authority: "synthetic".into(),
            instance: "00112233445566778899aabbccddeeff".into(),
            generation: 1,
        },
        compiler: revision("compiler"),
        design_contract: revision("design"),
        projection_contract: revision("projection"),
        semantics: request.graph.semantics.clone(),
        profile: structural.package.profile.revision.clone(),
        inputs: vec![],
    };
    let plan = TargetBindingPlanV1 {
        schema: "lwy.target-binding-plan".into(),
        major: 1,
        minor: 0,
        contract: revision("lwy.app.target-binding"),
        binding: binding.clone(),
        library: symbol.module.package.clone(),
        bundle_content: Digest("5".repeat(64)),
        index: vec![],
        instances: vec![],
    };
    let facts = TargetBindingPreInputsV1 {
        contract: &plan.contract,
        binding: &binding,
        library: &plan.library,
        bundle_content: &plan.bundle_content,
        builtins: &[],
        constructors: &[],
        native_events: &[],
        index: &[],
        catalogue_leaves: &[],
        grammar_leaves: &[],
        resources: &[],
        operations: &[],
        declarations: &[],
        types: &[],
        scalars: &[],
        array: &symbol,
        result: &symbol,
        size_error: &symbol,
        name_limits: BindingNameLimitsV1 {
            token: 1000,
            qualified: 10000,
            path: 10000,
        },
        package: &structural.package,
        helpers: &[],
        finite_helpers: &[],
        occupied: &[],
        dependency_artifacts: &Empty,
    };
    let inputs = TargetResourceInputsV1 {
        declarations: vec![],
        support_types: vec![],
    };
    let bound = TargetBoundRenderOptionsV1 {
        internal_hasher: None,
        structural: &structural,
        binding: &binding,
        resource_inputs: &inputs,
        binding_input: TargetBindingRenderInputV1 {
            plan: &plan,
            facts: &facts,
            artifact_path: "binding.json",
        },
    };
    let contract = revision("body");
    let capability = GeneratedFactoryLinkCapabilityV1 {
        contract: contract.clone(),
    };
    let profile = GeneratedBodyProfileV1 {
        profile: &structural.package.profile,
        contract: &contract,
        mode: GeneratedBodyProfileModeV1::ExecutableFactory,
        factory_link: Some(&capability),
    };
    let export = TargetSymbol {
        package: package(),
        module: vec!["generated".into()],
        name: "createModule".into(),
        kind: TargetSymbolKindV1::Function,
    };
    let second_export = TargetSymbol {
        name: "createSecondModule".into(),
        ..export.clone()
    };
    let factories = [
        GeneratedBodyFactoryRequirementV1 {
            export: &export,
            signature_contract: &contract,
            origin: OriginId(1),
        },
        GeneratedBodyFactoryRequirementV1 {
            export: &second_export,
            signature_contract: &contract,
            origin: OriginId(1),
        },
    ];
    let body = GeneratedBodyPreInputsV1 {
        profile: &profile,
        factories: &factories,
        definitions: &[],
        wrappers: &[],
        helpers: &[],
        representations: &[],
        contracts: &[],
    };
    let options = TargetGeneratedBoundRenderOptionsV1 {
        bound: &bound,
        body: &body,
    };
    let validation = RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    run(&request, &options, &validation);
}

#[test]
fn public_generated_route_returns_real_artifacts_and_retained_factory_link() {
    fixture(|request, options, validation| {
        let result = render_typescript_generated_bound_v1(request, options, validation).unwrap();
        let factory = result
            .body_links()
            .first()
            .expect("the requested empty factory is retained");
        assert_eq!(factory.factory().target.name, "createModule");
        let files = &result.types().rendered.files;
        let factory_source = files
            .iter()
            .find(|file| file.path == "generated.ts")
            .unwrap();
        let span = &factory.factory().span;
        let declaration =
            std::str::from_utf8(&factory_source.bytes[span.start as usize..span.end as usize])
                .unwrap();
        assert!(declaration.starts_with("export function createModule("));
        let second = result
            .body_links()
            .iter()
            .find(|link| link.factory().target.name == "createSecondModule")
            .expect("second selected factory survives in the same module");
        let span = &second.factory().span;
        assert!(
            std::str::from_utf8(&factory_source.bytes[span.start as usize..span.end as usize])
                .unwrap()
                .starts_with("export function createSecondModule(")
        );
        assert!(span.start > factory.factory().span.end);
        assert!(
            files
                .iter()
                .filter(|file| file.path == "generated.ts")
                .nth(1)
                .is_none()
        );
        assert!(
            files
                .iter()
                .any(|file| file.path == "lwy.target-type-resource.v1.json")
        );
        let manifest = files
            .iter()
            .find(|file| file.path == "package.json")
            .unwrap();
        let parsed: serde_json::Value = serde_json::from_slice(&manifest.bytes).unwrap();
        assert_eq!(parsed["exports"]["."]["default"], "./dist/index.js");
        assert_eq!(parsed["dependencies"]["@learnwy/app-core"], "0.1.0");
        if let Some(destination) = std::env::var_os("LWY_TASK55_EMIT_PATH") {
            let destination = std::path::PathBuf::from(destination);
            std::fs::create_dir_all(&destination).unwrap();
            for file in files {
                let path = destination.join(&file.path);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, &file.bytes).unwrap();
            }
        }
    });
}

#[test]
fn public_with_work_guard_rejects_foreign_control_before_profile_work() {
    fixture(|request, options, validation| {
        let probe = Continue;
        let source = SourceTargetRenderOptionsV1 {
            internal_hasher: options.bound.internal_hasher,
            structural: options.bound.structural,
            binding: options.bound.binding,
            resource_inputs: options.bound.resource_inputs,
            control: SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: 256,
            },
        };
        let bound = SourceTargetBoundRenderOptionsV1 {
            source: &source,
            binding_input: TargetBindingRenderInputV1 {
                plan: options.bound.binding_input.plan,
                facts: options.bound.binding_input.facts,
                artifact_path: options.bound.binding_input.artifact_path,
            },
        };
        let generated = SourceTargetGeneratedBoundRenderOptionsV1 {
            bound: &bound,
            body: options.body,
        };
        let foreign_control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 256,
        };
        let mut owner = SourceTargetWorkV1::new(request, &foreign_control, None).unwrap();
        let before = owner.performed();
        let result = render_typescript_source_types_generated_bound_with_work_v1(
            request, &generated, validation, &mut owner,
        );
        assert!(matches!(
            result,
            Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
                code: RenderRejectCode::ContractMismatch,
                ..
            }))
        ));
        assert!(owner.performed() - before < 8);
    });
}

struct Stop(Cell<RenderControlStateV1>);
impl RenderControlProbeV1 for Stop {
    fn poll(&self) -> RenderControlStateV1 {
        self.0.get()
    }
}
#[test]
fn public_with_work_preserves_spent_budget_and_sticky_invalidation() {
    fixture(|request, options, validation| {
        let probe = Stop(Cell::new(RenderControlStateV1::Continue));
        let source = SourceTargetRenderOptionsV1 {
            internal_hasher: options.bound.internal_hasher,
            structural: options.bound.structural,
            binding: options.bound.binding,
            resource_inputs: options.bound.resource_inputs,
            control: SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: 1,
            },
        };
        let bound = SourceTargetBoundRenderOptionsV1 {
            source: &source,
            binding_input: TargetBindingRenderInputV1 {
                plan: options.bound.binding_input.plan,
                facts: options.bound.binding_input.facts,
                artifact_path: options.bound.binding_input.artifact_path,
            },
        };
        let generated = SourceTargetGeneratedBoundRenderOptionsV1 {
            bound: &bound,
            body: options.body,
        };
        let mut owner = SourceTargetWorkV1::new(request, &source.control, None).unwrap();
        owner.tighten_steps(1).unwrap();
        owner.unit().unwrap();
        assert!(
            render_typescript_source_types_generated_bound_with_work_v1(
                request, &generated, validation, &mut owner
            )
            .is_err()
        );
        let mut owner = SourceTargetWorkV1::new(request, &source.control, None).unwrap();
        probe.0.set(RenderControlStateV1::Invalidated);
        assert!(matches!(
            render_typescript_source_types_generated_bound_with_work_v1(
                request, &generated, validation, &mut owner
            ),
            Err(SourceTypeRenderErrorV1::Invalidated)
        ));
        probe.0.set(RenderControlStateV1::Continue);
        assert!(matches!(
            owner.poll(),
            Err(SourceTypeRenderErrorV1::Invalidated)
        ));
    });
}

mod leaf;
mod support;
mod unit;
mod sum_fixture;
mod sums;
mod omissions;

mod native_support;
mod hash_support;
