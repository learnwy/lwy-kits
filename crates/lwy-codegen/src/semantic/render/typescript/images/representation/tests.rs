//! Storage classification uses the real controlled shared pre-emission view.
use crate::semantic::render::typescript::support::test_support::*;
use super::*;
use crate::semantic::{render_control::*, request::*};
use std::cell::Cell;
fn request(task: u32) -> TypeEmissionRequest {
    let mut request = super::super::super::text::tests::request();
    request.limits.steps = 10_000_000;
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
    for (id, shape) in [
        (1, TypeShape::Scalar(ScalarKind::Unit)),
        (
            task,
            TypeShape::Task {
                success: TypeId(1),
                error: TypeId(1),
            },
        ),
        (3, TypeShape::Option(TypeId(task))),
        (
            4,
            TypeShape::Result {
                ok: TypeId(3),
                error: TypeId(1),
            },
        ),
        (
            5,
            TypeShape::Outcome {
                success: TypeId(4),
                error: TypeId(1),
            },
        ),
        (6, TypeShape::Presence(TypeId(1))),
    ] {
        request.graph.nodes.push(TypeNode {
            id: TypeId(id),
            origin: OriginId(1),
            shape,
            derives: vec![],
        });
    }
    request.graph.roots = vec![TypeId(5), TypeId(6)];
    request
}
#[test]
fn owned_success_propagates_through_nested_sums_without_reclassifying_presence() {
    for task in [2, 900] {
        let request = request(task);
        let probe = Continue;
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 1,
        };
        with_type_view(&request, &control, |view, owner| {
            let ir = type_ir(view, owner).unwrap();
            for id in [3, 4, 5] {
                assert!(matches!(
                    &ir.iter().find(|t| t.id == TypeId(id)).unwrap().storage,
                    StorageIr::OwnedSum(_)
                ));
            }
            assert!(matches!(
                &ir.iter().find(|t| t.id == TypeId(6)).unwrap().storage,
                StorageIr::Root(RootPayload::Sum(SumStorage::Presence { value: TypeId(1) }))
            ));
            assert!(
                matches!(&ir.iter().find(|t|t.id==TypeId(3)).unwrap().storage,StorageIr::OwnedSum(SumStorage::Option {value}) if *value==TypeId(task))
            );
        });
    }
}
struct Probe(Cell<RenderControlStateV1>);
impl RenderControlProbeV1 for Probe {
    fn poll(&self) -> RenderControlStateV1 {
        self.0.get()
    }
}
#[test]
fn invalidation_before_storage_projection_returns_no_partial_ir() {
    let request = request(2);
    let probe = Probe(Cell::new(RenderControlStateV1::Continue));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    with_type_view(&request, &control, |view, owner| {
        probe.0.set(RenderControlStateV1::Invalidated);
        assert!(matches!(
            type_ir(view, owner),
            Err(SourceTypeRenderErrorV1::Invalidated)
        ));
        probe.0.set(RenderControlStateV1::Continue);
        assert!(matches!(
            type_ir(view, owner),
            Err(SourceTypeRenderErrorV1::Invalidated)
        ));
    });
}
