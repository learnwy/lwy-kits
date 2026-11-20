//! Synthetic private-owner boundary tests; these do not qualify pre/final admission.
use super::super::super::owner::Owned;
use super::super::super::*;
use crate::semantic::target_resource::wire::closed_wire::*;
use crate::semantic::{
    graph::*, render_control::*, request::*, symbol::*, target_resource::*, target_types::*,
};
use std::cell::Cell;
struct Probe(Cell<RenderControlStateV1>);
impl RenderControlProbeV1 for Probe {
    fn poll(&self) -> RenderControlStateV1 {
        self.0.get()
    }
}
fn digest() -> Digest {
    use sha2::{Digest as _, Sha256};
    Digest(format!(
        "{:x}",
        Sha256::digest(b"synthetic substitution contract")
    ))
}
pub(in crate::semantic::target_binding_plan) fn symbol(name: &str) -> RenderSymbolId {
    RenderSymbolId {
        module: ModuleId {
            package: PackageInstanceId {
                name: "synthetic.substitution".into(),
                version: SemVersion {
                    major: 1,
                    minor: 0,
                    patch: 0,
                    prerelease: None,
                    build: None,
                },
                source: digest(),
            },
            path: vec!["fixture".into()],
        },
        declaration_path: vec![name.into()],
        kind: DeclarationKind::BuiltinType,
        occurrence: None,
    }
}
pub(in crate::semantic::target_binding_plan) fn request() -> TypeEmissionRequest {
    let revision = Revision {
        component: "synthetic".into(),
        major: 1,
        minor: 0,
        patch: 0,
        content: digest(),
    };
    TypeEmissionRequest {
        graph: SemanticTypeGraph {
            schema: "lwy.semantic-types".into(),
            major: 1,
            minor: 0,
            semantics: revision,
            nodes: vec![],
            roots: vec![],
            aliases: vec![],
        },
        dialect: Dialect::Rust,
        module_names: vec![],
        native_exports: vec![],
        codecs: vec![],
        helper_contracts: vec![],
        origins: OriginTable {
            schema: "lwy.origins".into(),
            major: 1,
            minor: 0,
            snapshot: digest(),
            entries: vec![],
            mappings: vec![],
        },
        limits: RenderLimits {
            type_nodes: 64,
            artifact_files: 8,
            artifact_bytes: 1_000_000,
            steps: 1_000_000,
        },
    }
}

fn finalized(
    request: &TypeEmissionRequest,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> FinalizedTargetBoundTypesV1 {
    let identity = owner.bind_identity().unwrap();
    owner
        .with_wire(
            request,
            |k| {
                let revision = request.graph.semantics.clone();
                let binding = TargetRequestBindingV1 {
                    request: RequestInstanceV1 {
                        authority: "synthetic".into(),
                        instance: "0".repeat(32),
                        generation: 1,
                    },
                    compiler: revision.clone(),
                    design_contract: revision.clone(),
                    projection_contract: revision.clone(),
                    semantics: revision.clone(),
                    profile: revision.clone(),
                    inputs: vec![],
                };
                let plan = TargetBindingPlanV1 {
                    schema: "lwy.target-binding-plan".into(),
                    major: 1,
                    minor: 0,
                    contract: revision,
                    binding: binding.clone(),
                    library: symbol("owner").module.package,
                    bundle_content: digest(),
                    index: vec![],
                    instances: vec![],
                };
                let owned = Owned::copy(&plan, k)?;
                let resolved = ResolvedTargetBindingPlanV1 {
                    owned,
                    terminal: Cell::new(None),
                };
                let types = TargetTypesV1 {
                    rendered: RenderedTypes {
                        files: vec![],
                        symbols: vec![],
                        alias_symbols: vec![],
                        helper_requirements: vec![],
                        origins: request.origins.clone(),
                    },
                    api: TargetTypeApiV1 {
                        schema: "lwy.target-type-api".into(),
                        major: 1,
                        minor: 0,
                        dialect: request.dialect.clone(),
                        operations: vec![],
                        frames: vec![],
                        requirements: vec![],
                    },
                };
                let output = TargetBoundTypesV1 {
                    types: Some(types),
                    binding,
                    plan: resolved,
                    cleanup: Cleanup::new(0)?,
                    body_links: Vec::new(),
                };
                Ok::<_, TargetBindingReadErrorV1>(FinalizedTargetBoundTypesV1 { output, identity })
            },
            super::super::super::error::rejected,
        )
        .unwrap()
}
#[test]
fn final_publication_rejects_a_fresh_ledger_over_identical_request_and_control() {
    let request = request();
    let probe = Probe(Cell::new(RenderControlStateV1::Continue));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut original = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let candidate = finalized(&request, &mut original);
    let mut fresh = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    assert!(matches!(
        publish_target_bound_types_with_work_v1(candidate, &mut fresh),
        Err(SourceTypeRenderErrorV1::Rejected(_))
    ));
    let candidate = finalized(&request, &mut original);
    assert!(publish_target_bound_types_with_work_v1(candidate, &mut original).is_ok());
}
#[test]
fn source_bound_read_retains_the_first_terminal_without_retaining_the_probe() {
    let request = request();
    let probe = Probe(Cell::new(RenderControlStateV1::Continue));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let output =
        publish_target_bound_types_with_work_v1(finalized(&request, &mut owner), &mut owner)
            .unwrap()
            .into_source();
    probe.0.set(RenderControlStateV1::Cancelled);
    assert!(matches!(
        output.read(&control),
        Err(SourceTypeRenderErrorV1::Cancelled)
    ));
    probe.0.set(RenderControlStateV1::Invalidated);
    assert!(matches!(
        output.read(&control),
        Err(SourceTypeRenderErrorV1::Cancelled)
    ));
}
#[test]
fn sibling_source_control_guard_checks_exact_objects_and_preserves_the_first_stop() {
    let request = request();
    let probe = Probe(Cell::new(RenderControlStateV1::Continue));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let copied_control = control;
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    owner.unit().unwrap();
    owner.check(&request, Some(&control)).unwrap();
    assert!(matches!(
        owner.check(&request, Some(&copied_control)),
        Err(SourceTypeRenderErrorV1::Rejected(_))
    ));
    owner.check(&request, Some(&control)).unwrap();
    let copied_request = request.clone();
    assert!(matches!(
        owner.check(&copied_request, Some(&control)),
        Err(SourceTypeRenderErrorV1::Rejected(_))
    ));
    probe.0.set(RenderControlStateV1::Cancelled);
    assert!(matches!(
        owner.check(&request, Some(&copied_control)),
        Err(SourceTypeRenderErrorV1::Cancelled)
    ));
    probe.0.set(RenderControlStateV1::Invalidated);
    assert!(matches!(
        owner.check(&request, Some(&control)),
        Err(SourceTypeRenderErrorV1::Cancelled)
    ));
}
#[test]
fn stop_before_publication_returns_no_output_and_disposal_allocates_nothing() {
    let request = request();
    let probe = Probe(Cell::new(RenderControlStateV1::Continue));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let candidate = finalized(&request, &mut owner);
    probe.0.set(RenderControlStateV1::Invalidated);
    crate::semantic::cleanup_observer::reset();
    let observation = crate::semantic::cleanup_observer::begin();
    let result = publish_target_bound_types_with_work_v1(candidate, &mut owner);
    drop(observation);
    assert!(matches!(result, Err(SourceTypeRenderErrorV1::Invalidated)));
    assert_eq!(
        crate::semantic::cleanup_observer::allocation_counts(),
        (0, 0)
    );
}

#[test]
fn actual_aggregate_copier_reserves_wide_and_deep_reference_cleanup_before_a_stop() {
    let mut request = request();
    request.limits.steps = u64::MAX;
    let probe = Probe(Cell::new(RenderControlStateV1::Continue));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let mut base = finalized(&request, &mut owner);
    let mut types = base.output.types.take().unwrap();
    let mut reference = TargetTypeRefV1::Library {
        declaration: symbol("wide"),
        arguments: (0..4096)
            .map(|_| TargetTypeRefV1::Graph(TypeId(1)))
            .collect(),
    };
    for _ in 0..256 {
        reference = TargetTypeRefV1::Library {
            declaration: symbol("deep"),
            arguments: vec![reference],
        };
    }
    types.api.operations.push(TypeOperationV1 {
        type_id: TypeId(1),
        role: ValueOperationRoleV1::Clone,
        member: None,
        target: EmittedSymbol {
            module: vec![],
            name: "synthetic".into(),
            artifact: "synthetic.rs".into(),
        },
        signature: ConcreteTargetSignatureV1 {
            context: TargetContextV1::Call,
            parameters: vec![],
            returns: reference,
            return_ownership: ReturnOwnership::Value,
            convention: TargetConventionV1::Leaf,
        },
        visibility: TargetVisibilityV1::Public,
        ownership: vec![],
        return_ownership: ReturnOwnership::Value,
    });
    let binding = base.output.binding.clone();
    let plan = TargetBindingPlanV1 {
        schema: "lwy.target-binding-plan".into(),
        major: 1,
        minor: 0,
        contract: request.graph.semantics.clone(),
        binding: binding.clone(),
        library: symbol("owner").module.package,
        bundle_content: digest(),
        index: vec![],
        instances: vec![],
    };
    let copied = owner
        .with_wire(
            &request,
            |k| {
                let plan = ResolvedTargetBindingPlanV1 {
                    owned: Owned::copy(&plan, k)?,
                    terminal: Cell::new(None),
                };
                super::bound_final::copy_output(&types, &binding, plan, k)
            },
            super::super::super::error::rejected,
        )
        .unwrap();
    let identity = owner.bind_identity().unwrap();
    let finalized = FinalizedTargetBoundTypesV1 {
        output: copied,
        identity,
    };
    probe.0.set(RenderControlStateV1::Cancelled);
    crate::semantic::cleanup_observer::reset();
    let observation = crate::semantic::cleanup_observer::begin();
    let result = publish_target_bound_types_with_work_v1(finalized, &mut owner);
    drop(observation);
    assert!(matches!(result, Err(SourceTypeRenderErrorV1::Cancelled)));
    assert_eq!(
        crate::semantic::cleanup_observer::allocation_counts(),
        (0, 0)
    );
}
