#[path = "target-resource-support/mod.rs"]
mod support;
use lwy_codegen::semantic::{render_control::*, target_resource::*, validate::*};
use std::cell::Cell;
use support::*;
struct Probe {
    polls: Cell<u64>,
    stop_at: u64,
    state: RenderControlStateV1,
}
impl RenderControlProbeV1 for Probe {
    fn poll(&self) -> RenderControlStateV1 {
        let next = self.polls.get() + 1;
        self.polls.set(next);
        if next >= self.stop_at {
            self.state
        } else {
            RenderControlStateV1::Continue
        }
    }
}
#[test]
fn cancellation_and_invalidation_interrupt_real_resource_assembly_without_an_artifact() {
    for state in [
        RenderControlStateV1::Cancelled,
        RenderControlStateV1::Invalidated,
    ] {
        for stop_at in [1, 8, 64, 512, 4096] {
            let (request, types, projection) = fixture(None);
            let probe = Probe {
                polls: Cell::new(0),
                stop_at,
                state,
            };
            let result = target_type_resource_controlled_v1(
                &request,
                &types,
                &projection,
                &SourceRenderControlV1 {
                    probe: &probe,
                    max_work_between_polls: 1,
                },
            );
            let expected = if state == RenderControlStateV1::Cancelled {
                SourceTypeRenderErrorV1::Cancelled
            } else {
                SourceTypeRenderErrorV1::Invalidated
            };
            assert!(matches!(result,Err(error)if error==expected));
            assert_eq!(
                probe.polls.get(),
                stop_at,
                "disposal must not poll after the first terminal observation"
            );
        }
    }
}
#[test]
fn both_supported_interval_extremes_complete_the_same_exact_resource_bytes() {
    let (request, types, projection) = fixture(Some(i32::MIN));
    let ordinary = target_type_resource_v1(&request, &types, &projection).unwrap();
    for interval in [1, 256] {
        let probe = Probe {
            polls: Cell::new(0),
            stop_at: u64::MAX,
            state: RenderControlStateV1::Cancelled,
        };
        let resource = target_type_resource_controlled_v1(
            &request,
            &types,
            &projection,
            &SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: interval,
            },
        )
        .unwrap();
        assert_eq!(resource, ordinary);
    }
}
#[test]
fn control_configuration_and_pre_rejection_stop_use_distinct_channels() {
    let (request, types, mut projection) = fixture(None);
    for interval in [0, 257] {
        let probe = Probe {
            polls: Cell::new(0),
            stop_at: u64::MAX,
            state: RenderControlStateV1::Cancelled,
        };
        assert!(matches!(
            target_type_resource_controlled_v1(
                &request,
                &types,
                &projection,
                &SourceRenderControlV1 {
                    probe: &probe,
                    max_work_between_polls: interval
                }
            ),
            Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
                code: RenderRejectCode::ContractMismatch,
                ..
            }))
        ));
    }
    projection.operation_links[0].definition = DefinitionIdV1(99);
    let probe = Probe {
        polls: Cell::new(0),
        stop_at: u64::MAX,
        state: RenderControlStateV1::Cancelled,
    };
    assert!(matches!(
        target_type_resource_controlled_v1(
            &request,
            &types,
            &projection,
            &SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: 1
            }
        ),
        Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
            code: RenderRejectCode::GraphInvalid,
            ..
        }))
    ));
    let probe = Probe {
        polls: Cell::new(0),
        stop_at: 1,
        state: RenderControlStateV1::Invalidated,
    };
    assert!(matches!(
        target_type_resource_controlled_v1(
            &request,
            &types,
            &projection,
            &SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: 1
            }
        ),
        Err(SourceTypeRenderErrorV1::Invalidated)
    ));
}
