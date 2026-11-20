//! Encoding preserves canonical bytes, quotas and control while eliminating a traversal.
use super::super::super::{
    wire::Wire, wire::codec::wire_stack::Stack, wire::codec::wire_write,
};
use super::*;
use crate::semantic::render_control::*;
use std::cell::Cell;

struct Continue;
impl RenderControlProbeV1 for Continue {
    fn poll(&self) -> RenderControlStateV1 {
        RenderControlStateV1::Continue
    }
}
fn work(steps: u64) -> RenderWorkV1<'static> {
    RenderWorkV1::new(
        SourceRenderControlV1 {
            probe: &Continue,
            max_work_between_polls: 256,
        },
        steps,
    )
    .unwrap()
}

// The previous two-traversal encoder is a compatibility and cost reference.
fn previous(value: &dyn Wire, limit: u64, work: &mut RenderWorkV1<'_>) -> Result<Vec<u8>, E> {
    let mut measuring = wire_write::Writer {
        tasks: Stack::new(),
        pending: Stack::new(),
        work,
        output: None,
        length: 0,
        limit,
    };
    measuring.run_for_test(value)?;
    let length = measuring.length;
    let output = RenderBufferV1::new(length, limit, measuring.work).map_err(|_| E::Limit)?;
    let mut emitting = wire_write::Writer {
        tasks: Stack::new(),
        pending: Stack::new(),
        work: measuring.work,
        output: Some(output),
        length: 0,
        limit,
    };
    emitting.run_for_test(value)?;
    emitting
        .output
        .take()
        .unwrap()
        .finish(emitting.work)
        .map_err(|_| E::Limit)
}

#[test]
fn canonical_bytes_and_byte_limit_match_previous_writer() {
    let inputs = vec![String::new(), "plain".into(), "漢😀\"\\\n\0".into()];
    let mut first = work(1_000_000);
    let bytes = wire_write::encode(&inputs, 1_000_000, &mut first).unwrap();
    let mut old = work(1_000_000);
    assert_eq!(bytes, previous(&inputs, 1_000_000, &mut old).unwrap());
    assert_eq!(
        std::str::from_utf8(&bytes).unwrap(),
        "[\"\",\"plain\",\"漢😀\\\"\\\\\\u000a\\u0000\"]"
    );
    let mut exact = work(1_000_000);
    assert_eq!(
        wire_write::encode(&inputs, bytes.len() as u64, &mut exact).unwrap(),
        bytes
    );
    let mut short = work(1_000_000);
    assert!(matches!(
        wire_write::encode(&inputs, bytes.len() as u64 - 1, &mut short),
        Err(E::Limit)
    ));
}

#[test]
fn many_values_keep_byte_charges_and_avoid_a_full_second_typed_traversal() {
    let values = vec!["value".to_string(); 1024];
    let mut new = work(1_000_000);
    let bytes = wire_write::encode(&values, 1_000_000, &mut new).unwrap();
    let mut old = work(1_000_000);
    assert_eq!(bytes, previous(&values, 1_000_000, &mut old).unwrap());
    assert!(new.performed() >= bytes.len() as u64);
    assert!(new.performed() < old.performed());
    let mut insufficient = work(bytes.len() as u64 - 1);
    assert!(matches!(
        wire_write::encode(&values, 1_000_000, &mut insufficient),
        Err(E::Limit)
    ));
}

#[test]
fn cancellation_and_invalidation_remain_latched_during_encoding() {
    struct Stop {
        calls: Cell<u32>,
        state: RenderControlStateV1,
    }
    impl RenderControlProbeV1 for Stop {
        fn poll(&self) -> RenderControlStateV1 {
            self.calls.set(self.calls.get() + 1);
            if self.calls.get() >= 4 {
                self.state
            } else {
                RenderControlStateV1::Continue
            }
        }
    }
    for state in [
        RenderControlStateV1::Cancelled,
        RenderControlStateV1::Invalidated,
    ] {
        let probe = Stop {
            calls: Cell::new(0),
            state,
        };
        let mut work = RenderWorkV1::new(
            SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: 1,
            },
            100_000,
        )
        .unwrap();
        assert!(matches!(
            wire_write::encode(&"x".repeat(4096), 1_000_000, &mut work),
            Err(E::Limit)
        ));
        assert!(matches!(
            (state, work.poll()),
            (
                RenderControlStateV1::Cancelled,
                Err(SourceTypeRenderErrorV1::Cancelled)
            ) | (
                RenderControlStateV1::Invalidated,
                Err(SourceTypeRenderErrorV1::Invalidated)
            )
        ));
    }
}
