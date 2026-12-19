//! Preparation copies keep typed ownership, validation and guarded reconstruction.
use super::super::super::{TargetResourceReadErrorV1 as E, kernel::Kernel};
use super::super::wire::Cleanup;
use super::wire_materialization_tests::{Guard, control, value};
use crate::semantic::{graph::Digest, render_control::*, request::DeclType};
use std::cell::Cell;

#[test]
fn preparation_byte_work_copy_preserves_values_ownership_and_byte_ceiling() {
    let original = value();
    let mut work = RenderWorkV1::new(control(), 10_000_000).unwrap();
    let mut k = Kernel {
        work: &mut work,
        bytes: 1_000_000,
    };
    let expected = k.key(&original).unwrap();
    k.bytes = expected.len() as u64;
    let mut copy = k.copy(&original).unwrap();
    assert_eq!(copy, original);
    assert_eq!(k.key(&copy).unwrap(), expected);
    copy.text.push('x');
    assert_eq!(original, value());
    assert_ne!(copy.text, original.text);
    k.bytes -= 1;
    assert!(matches!(k.copy(&original), Err(E::Limit)));
}

#[test]
fn preparation_byte_work_copy_rejects_late_invalid_content() {
    let input = vec![
        Digest("a".repeat(64)),
        Digest(format!("{}G", "a".repeat(63))),
    ];
    let mut work = RenderWorkV1::new(control(), 1_000_000).unwrap();
    let mut k = Kernel {
        work: &mut work,
        bytes: 1_000_000,
    };
    assert!(matches!(k.key(&input), Err(E::Encoding)));
    assert!(matches!(k.copy(&input), Err(E::Encoding)));
}

#[test]
fn preparation_byte_work_copy_fits_without_serializing_and_parsing_bytes() {
    let input = "x".repeat(8192);
    let budget = 32_768;
    let mut work = RenderWorkV1::new(control(), budget).unwrap();
    let mut k = Kernel {
        work: &mut work,
        bytes: 10_000,
    };
    assert_eq!(k.copy(&input).unwrap(), input);
    assert!(k.performed() < budget);
    let mut work = RenderWorkV1::new(control(), budget).unwrap();
    let mut k = Kernel {
        work: &mut work,
        bytes: 10_000,
    };
    let bytes = k.key(&input).unwrap();
    assert!(matches!(
        k.decode_with_cleanup::<String>(&bytes),
        Err(E::Limit)
    ));
}

fn assert_boundary(
    state: RenderControlStateV1,
    operation: impl FnOnce(&mut Kernel<'_, '_>) -> Result<(), E>,
) {
    struct Probe {
        polls: Cell<u64>,
        state: Cell<RenderControlStateV1>,
    }
    impl RenderControlProbeV1 for Probe {
        fn poll(&self) -> RenderControlStateV1 {
            let previous = self.polls.replace(self.polls.get() + 1);
            if previous == 0 {
                RenderControlStateV1::Continue
            } else {
                self.state.get()
            }
        }
    }
    let probe = Probe {
        polls: Cell::new(0),
        state: Cell::new(state),
    };
    let mut work = RenderWorkV1::new(
        SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 256,
        },
        1_000,
    )
    .unwrap();
    let mut k = Kernel {
        work: &mut work,
        bytes: 100,
    };
    assert!(matches!(operation(&mut k), Err(E::Limit)));
    // This tiny value cannot trigger a periodic poll: the final boundary must poll.
    assert!(k.performed() < 256);
    assert_eq!(probe.polls.get(), 2);
    probe.state.set(RenderControlStateV1::Continue);
    let expected = match state {
        RenderControlStateV1::Cancelled => SourceTypeRenderErrorV1::Cancelled,
        RenderControlStateV1::Invalidated => SourceTypeRenderErrorV1::Invalidated,
        RenderControlStateV1::Continue => unreachable!(),
    };
    assert_eq!(k.work.poll(), Err(expected));
}

#[test]
fn preparation_byte_work_size_and_copy_poll_boundary_and_latch_first_terminal() {
    for state in [
        RenderControlStateV1::Cancelled,
        RenderControlStateV1::Invalidated,
    ] {
        assert_boundary(state, |k| k.encoded_len(&true).map(|_| ()));
        assert_boundary(state, |k| k.copy(&true).map(|_| ()));
    }
}

#[test]
fn preparation_byte_work_copy_cleans_deep_partial_values_on_small_stack() {
    std::thread::Builder::new()
        .stack_size(128 * 1024)
        .spawn(|| {
            let mut original = DeclType::SelfType;
            for _ in 0..10_000 {
                original = DeclType::Tuple(vec![original]);
            }
            let original = Guard(Some(original), Cleanup::new(20_001).unwrap());
            let mut copy = Guard(None, Cleanup::new(20_001).unwrap());
            let mut work = RenderWorkV1::new(control(), 10_000_000).unwrap();
            let mut k = Kernel {
                work: &mut work,
                bytes: 10_000_000,
            };
            copy.0 = Some(k.copy(original.0.as_ref().unwrap()).unwrap());
            let mut cursor = copy.0.as_ref().unwrap();
            let mut depth = 0;
            while let DeclType::Tuple(children) = cursor {
                assert_eq!(children.len(), 1);
                cursor = &children[0];
                depth += 1;
            }
            assert!(matches!(cursor, DeclType::SelfType));
            assert_eq!(depth, 10_000);
            drop(copy);
            for budget in [1, 100, 10_000, 300_000] {
                let mut partial = Guard(None, Cleanup::new(20_001).unwrap());
                let mut work = RenderWorkV1::new(control(), budget).unwrap();
                let mut k = Kernel {
                    work: &mut work,
                    bytes: 10_000_000,
                };
                let result = k.copy(original.0.as_ref().unwrap());
                let limited = matches!(&result, Err(E::Limit));
                if let Ok(value) = result {
                    partial.0 = Some(value);
                }
                assert!(limited);
            }
            // Find the Reader boundary from actual typed traversal, rather than an offset snapshot.
            let units = Cell::new(0);
            let mut work = RenderWorkV1::new(control(), 10_000_000).unwrap();
            work.count_units(&units);
            drop(
                super::super::wire_materialize::materialize(
                    original.0.as_ref().unwrap(),
                    10_000_000,
                    &mut work,
                )
                .unwrap(),
            );
            let threshold = units.get() + 100;
            struct Probe<'a> {
                units: &'a Cell<u64>,
                threshold: u64,
                state: RenderControlStateV1,
            }
            impl RenderControlProbeV1 for Probe<'_> {
                fn poll(&self) -> RenderControlStateV1 {
                    if self.units.get() >= self.threshold {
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
                units.set(0);
                let probe = Probe {
                    units: &units,
                    threshold,
                    state,
                };
                let mut work = RenderWorkV1::new(
                    SourceRenderControlV1 {
                        probe: &probe,
                        max_work_between_polls: 1,
                    },
                    10_000_000,
                )
                .unwrap();
                work.count_units(&units);
                let mut partial = Guard(None, Cleanup::new(20_001).unwrap());
                let mut k = Kernel {
                    work: &mut work,
                    bytes: 10_000_000,
                };
                let result = k.copy(original.0.as_ref().unwrap());
                let limited = matches!(&result, Err(E::Limit));
                if let Ok(value) = result {
                    partial.0 = Some(value);
                }
                assert!(limited);
                assert!(units.get() >= threshold);
                assert!(matches!(
                    (state, k.work.poll()),
                    (
                        RenderControlStateV1::Cancelled,
                        Err(SourceTypeRenderErrorV1::Cancelled)
                    ) | (
                        RenderControlStateV1::Invalidated,
                        Err(SourceTypeRenderErrorV1::Invalidated)
                    )
                ));
            }
        })
        .unwrap()
        .join()
        .unwrap();
}
