//! Synthetic non-Range codec preparation through the actual shared view.
use super::*;
use crate::semantic::{
    codec_plan::*, graph::*, render_control::*, request::*, target_resource::*, target_types::*,
    validate::*,
};
use std::cell::Cell;
thread_local! { static PLANNING: Cell<bool> = const { Cell::new(false) }; }
pub(in crate::semantic::render::typescript) struct Planning;
impl Planning {
    pub(in crate::semantic::render::typescript) fn enter() -> Self {
        PLANNING.set(true);
        Self
    }
}
impl Drop for Planning {
    fn drop(&mut self) {
        PLANNING.set(false);
    }
}
fn revision(component: &str) -> Revision {
    Revision {
        component: component.into(),
        major: 1,
        minor: 0,
        patch: 0,
        content: Digest("1".repeat(64)),
    }
}
fn request() -> TypeEmissionRequest {
    let mut request = crate::semantic::render::typescript::text::tests::request();
    request.graph.semantics = revision("synthetic");
    request.limits.steps = 10_000_000;
    request.limits.artifact_bytes = 1_000_000;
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
        id: TypeId(11),
        origin: OriginId(1),
        shape: TypeShape::Scalar(ScalarKind::Int32),
        derives: vec![],
    });
    request.graph.roots.push(TypeId(11));
    request.codecs.push(CodecRequest {
        root: TypeId(11),
        identity: CodecIdentity {
            edition: "L1".into(),
            package: "synthetic".into(),
            module: "fixture".into(),
            root_type: "Count".into(),
            profile: CodecProfile::PortableJsonV1,
            schema_version: 1,
        },
        newtype_conversions: vec![],
    });
    request
}
struct Probe {
    state: Cell<RenderControlStateV1>,
    polls: Cell<u64>,
    stop_at: Cell<u64>,
    stopped_in_planner: Cell<bool>,
}
impl RenderControlProbeV1 for Probe {
    fn poll(&self) -> RenderControlStateV1 {
        let next = self.polls.get() + 1;
        self.polls.set(next);
        if next >= self.stop_at.get() {
            if self.state.get() != RenderControlStateV1::Continue && PLANNING.get() {
                self.stopped_in_planner.set(true);
            }
            self.state.get()
        } else {
            RenderControlStateV1::Continue
        }
    }
}
fn with_view(run: impl FnOnce(&PreparedTargetTypeViewV1, &Probe, &mut SourceTargetWorkV1<'_, '_>)) {
    let request = request();
    let probe = Probe {
        state: Cell::new(RenderControlStateV1::Continue),
        polls: Cell::new(0),
        stop_at: Cell::new(u64::MAX),
        stopped_in_planner: Cell::new(false),
    };
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let structural = TargetRenderOptionsV1 {
        package: TargetPackagePlanV1 {
            profile: ProfileId {
                id: "synthetic".into(),
                revision: revision("profile"),
            },
            package: NativePackageRef {
                ecosystem: PackageEcosystemV1::Npm,
                identity: "synthetic".into(),
                version: "1.0.0".into(),
                content: Digest("2".repeat(64)),
                public_entry: "synthetic".into(),
            },
            module_roots: vec![],
            dependencies: vec![],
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
        profile: revision("profile"),
        inputs: vec![],
    };
    let inputs = TargetResourceInputsV1 {
        declarations: vec![],
        support_types: vec![],
    };
    let validation = RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    let view = prepare_target_type_view_with_work_v1(
        &request,
        &TargetTypeAssemblyOptionsV1 {
            internal_hasher: None,
            structural: &structural,
            binding: &binding,
            resource_inputs: &inputs,
        },
        &validation,
        &mut owner,
    )
    .unwrap();
    run(&view, &probe, &mut owner);
}
#[test]
fn non_range_codec_uses_real_schema_and_exact_source_map() {
    with_view(|view, _, owner| {
        let plans = projections(view, owner).unwrap();
        let plan = &plans[0];
        assert_eq!(plan.root, TypeId(11));
        assert_eq!(plan.request_index, 0);
        assert_eq!(plan.identity.root_type, "Count");
        assert!(plan.range_support.is_empty());
        let mapping = plan
            .source_nodes
            .iter()
            .find(|m| m.type_id == TypeId(11))
            .unwrap();
        assert_eq!(plan.descriptor.root, mapping.schema_id);
        assert!(matches!(
            plan.descriptor.definitions.get(&mapping.schema_id),
            Some(SchemaNode::Scalar(ScalarKind::Int32))
        ));
    });
}
#[test]
fn codec_planning_preserves_mid_stage_stop_and_prior_budget() {
    with_view(|view, probe, owner| {
        probe.state.set(RenderControlStateV1::Invalidated);
        probe.stop_at.set(probe.polls.get() + 30);
        assert!(matches!(
            projections(view, owner),
            Err(SourceTypeRenderErrorV1::Invalidated)
        ));
        assert!(probe.stopped_in_planner.get());
    });
    with_view(|view, _, owner| {
        owner.tighten_steps(owner.performed() + 8).unwrap();
        assert!(
            matches!(projections(view, owner), Err(SourceTypeRenderErrorV1::Rejected(e)) if e.code == RenderRejectCode::Limit)
        );
    });
}
