//! Compare independently validated canonical bytes, including late failures.
use super::super::super::TargetResourceReadErrorV1 as E;
use super::super::{codec::wire_write, wire::Wire, wire_compare};
use crate::semantic::{graph::*, render_control::*, request::*};
use std::cell::Cell;
fn control() -> SourceRenderControlV1<'static> {
    SourceRenderControlV1 {
        probe: &super::super::super::assembly::admission::admit::Continue,
        max_work_between_polls: 1,
    }
}
fn canonical<T: Wire>(a: &T, b: &T) -> bool {
    let mut work = RenderWorkV1::new(control(), 10_000_000).unwrap();
    wire_write::encode(a, 10_000_000, &mut work).unwrap()
        == wire_write::encode(b, 10_000_000, &mut work).unwrap()
}
fn compared<T: Wire>(a: &T, b: &T) -> bool {
    let mut work = RenderWorkV1::new(control(), 10_000_000).unwrap();
    wire_compare::equal(a, b, 10_000_000, &mut work).unwrap()
}
fn revision() -> Revision {
    Revision {
        component: "fixture".into(),
        major: 1,
        minor: 0,
        patch: 0,
        content: Digest("0".repeat(64)),
    }
}
fn helper() -> HelperContract {
    HelperContract {
        id: "helper".into(),
        revision: revision(),
        public_entry: "entry".into(),
        symbols: vec![HelperSymbol {
            id: "late".into(),
            signature: DeclSignature {
                type_parameters: vec![],
                const_parameters: vec![],
                codec_profile_parameters: vec![],
                parameters: vec![],
                returns: DeclType::Tuple(vec![DeclType::SelfType]),
                return_ownership: ReturnOwnership::Value,
                call_mode: DeclCallMode::Sync,
                effects: vec![],
            },
            abi: Some(RenderAbiContract {
                id: "abi".into(),
                major: 1,
                minor: 0,
                calling_convention: CallingConvention::C,
                target_triple: "test".into(),
                pointer_bits: 64,
                byte_bits: 8,
                endianness: Endianness::Little,
                layout: AbiLayout::OpaqueV1,
                allocator_id: None,
                panic_exception_mode: PanicExceptionMode::NoForeignUnwind,
                thread_contract: revision(),
            }),
        }],
        algorithm_revision: revision(),
        data_revisions: vec![revision()],
        catalogue_leaves: vec!["leaf".into()],
        transitive: vec![],
    }
}
#[test]
fn canonical_comparison_matches_byte_codec_for_escapes_numbers_and_full_helper_fields() {
    let text = (0..=127).map(char::from).collect::<String>() + "漢😀";
    for (a, b) in [
        (text.clone(), text.clone()),
        (text.clone(), text + "different"),
        (String::new(), "x".into()),
    ] {
        assert_eq!(compared(&a, &b), canonical(&a, &b));
    }
    for (a, b) in [(i32::MIN, i32::MIN), (i32::MIN, i32::MAX), (0, -1)] {
        assert_eq!(compared(&a, &b), canonical(&a, &b));
    }
    for (a, b) in [(u64::MAX, u64::MAX), (0, u64::MAX)] {
        assert_eq!(compared(&a, &b), canonical(&a, &b));
    }
    let a = helper();
    assert!(compared(&a, &helper()));
    let mut b = helper();
    b.symbols[0].signature.returns = DeclType::Parameter(7);
    assert!(!compared(&a, &b));
    assert_eq!(compared(&a, &b), canonical(&a, &b));
    b = helper();
    b.symbols[0].abi.as_mut().unwrap().allocator_id = Some("late".into());
    assert!(!compared(&a, &b));
    b = helper();
    b.data_revisions[0].patch = 1;
    assert!(!compared(&a, &b));
}
#[test]
fn canonical_comparison_validates_late_data_and_each_byte_bound_before_mismatch() {
    let a = helper();
    let mut b = helper();
    b.id = "different".into();
    b.data_revisions[0].content = Digest("invalid".into());
    let mut work = RenderWorkV1::new(control(), 10_000_000).unwrap();
    assert!(matches!(
        wire_compare::equal(&a, &b, 10_000_000, &mut work),
        Err(E::Encoding)
    ));
    let a = "different".to_string();
    let b = "x".repeat(100);
    let mut work = RenderWorkV1::new(control(), 10_000_000).unwrap();
    assert!(matches!(
        wire_compare::equal(&a, &b, 50, &mut work),
        Err(E::Limit)
    ));
    let mut work = RenderWorkV1::new(control(), 10_000_000).unwrap();
    assert!(matches!(
        wire_compare::equal(&b, &a, 50, &mut work),
        Err(E::Limit)
    ));
    let mut work = RenderWorkV1::new(control(), 10_000_000).unwrap();
    assert!(wire_compare::equal(&b, &b, 102, &mut work).unwrap());
}
#[test]
fn canonical_comparison_uses_one_validation_pass_and_latches_control() {
    let input = "x".repeat(8192);
    let mut work = RenderWorkV1::new(control(), 32_768).unwrap();
    assert!(wire_compare::equal(&input, &input, 10_000_000, &mut work).unwrap());
    let mut work = RenderWorkV1::new(control(), 32_768).unwrap();
    let old = (|| {
        let a = wire_write::encode(&input, 10_000_000, &mut work)?;
        let b = wire_write::encode(&input, 10_000_000, &mut work)?;
        work.compare_bytes(&a, &b).map_err(|_| E::Limit)
    })();
    assert!(matches!(old, Err(E::Limit)));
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
    let units = Cell::new(0);
    let mut work = RenderWorkV1::new(control(), 1_000_000).unwrap();
    work.count_units(&units);
    drop(wire_write::sequence(&input, 10_000_000, &mut work).unwrap());
    let left = units.get();
    drop(wire_write::sequence(&input, 10_000_000, &mut work).unwrap());
    let both = units.get();
    for threshold in [left / 2, left + left / 2, both + 1] {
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
                1_000_000,
            )
            .unwrap();
            work.count_units(&units);
            assert!(matches!(
                wire_compare::equal(&input, &input, 10_000_000, &mut work),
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
}
#[test]
fn canonical_comparison_keeps_deep_inputs_guarded_on_partial_sequence_failure() {
    std::thread::Builder::new()
        .stack_size(128 * 1024)
        .spawn(|| {
            use super::super::wire::Cleanup;
            use super::wire_materialization_tests::Guard;
            let mut input = DeclType::Tuple((0..2048).map(DeclType::Parameter).collect());
            for _ in 0..10000 {
                input = DeclType::Tuple(vec![input]);
            }
            let input = Guard(Some(input), Cleanup::new(30001).unwrap());
            let mut work = RenderWorkV1::new(control(), 10_000_000).unwrap();
            assert!(
                wire_compare::equal(
                    input.0.as_ref().unwrap(),
                    input.0.as_ref().unwrap(),
                    10_000_000,
                    &mut work
                )
                .unwrap()
            );
            for budget in [1, 100, 10_000] {
                let mut work = RenderWorkV1::new(control(), budget).unwrap();
                assert!(matches!(
                    wire_compare::equal(
                        input.0.as_ref().unwrap(),
                        input.0.as_ref().unwrap(),
                        10_000_000,
                        &mut work
                    ),
                    Err(E::Limit)
                ));
            }
        })
        .unwrap()
        .join()
        .unwrap();
}
#[test]
fn canonical_comparison_static_field_skip_never_skips_payload_or_misaligned_bytes() {
    use super::super::wire_sequence::{Atom, Sequence};
    let mut work = RenderWorkV1::new(control(), 1_000_000).unwrap();
    let mut left = Sequence::new(1_000_000);
    let mut right = Sequence::new(1_000_000);
    static KEY: &str = "field";
    const BYTES: u64 = super::super::codec::wire_write::Writer::field_bytes("field");
    left.push(
        Atom::Field {
            name: KEY,
            bytes: BYTES,
        },
        &mut work,
    )
    .unwrap();
    right
        .push(
            Atom::Field {
                name: KEY,
                bytes: BYTES,
            },
            &mut work,
        )
        .unwrap();
    left.push(Atom::Text("payload-left"), &mut work).unwrap();
    right.push(Atom::Text("payload-right"), &mut work).unwrap();
    let mut a = left.iter();
    let mut b = right.iter();
    assert!(a.skip_same_field(&mut b));
    assert!(!a.skip_same_field(&mut b));
    assert_ne!(a.collect::<Vec<_>>(), b.collect::<Vec<_>>());
    let mut left = Sequence::new(1_000_000);
    let mut right = Sequence::new(1_000_000);
    left.push(
        Atom::Field {
            name: KEY,
            bytes: BYTES,
        },
        &mut work,
    )
    .unwrap();
    right.push(Atom::Text(KEY), &mut work).unwrap();
    let mut a = left.iter();
    let mut b = right.iter();
    assert!(!a.skip_same_field(&mut b));
    assert_eq!(a.collect::<Vec<_>>(), b.collect::<Vec<_>>());
    let mut bounded = Sequence::new(BYTES - 1);
    assert!(matches!(
        bounded.push(
            Atom::Field {
                name: KEY,
                bytes: BYTES
            },
            &mut work
        ),
        Err(E::Limit)
    ));
}
#[test]
fn canonical_comparison_sizing_static_fields_still_emits_exact_bytes() {
    let value = helper();
    let mut work = RenderWorkV1::new(control(), 1_000_000).unwrap();
    let bytes = wire_write::encode(&value, 1_000_000, &mut work).unwrap();
    let mut work = RenderWorkV1::new(control(), 1_000_000).unwrap();
    let sequence = wire_write::sequence(&value, bytes.len() as u64, &mut work).unwrap();
    assert_eq!(sequence.iter().collect::<Vec<_>>(), bytes);
    let mut work = RenderWorkV1::new(control(), 1_000_000).unwrap();
    assert!(matches!(
        wire_write::sequence(&value, bytes.len() as u64 - 1, &mut work),
        Err(E::Limit)
    ));
    let mut work = RenderWorkV1::new(control(), 1_000_000).unwrap();
    assert!(matches!(
        wire_write::encode(&value, bytes.len() as u64 - 1, &mut work),
        Err(E::Limit)
    ));
}
