//! Grouped schema prefixes must emit the exact old canonical bytes and visit late data.
use super::super::super::TargetResourceReadErrorV1 as E;
use super::super::{
    codec::wire_write,
    wire_compare,
    wire_sequence::{Atom, Sequence},
};
use super::wire_materialization_tests::{control, value};
use crate::semantic::{graph::Digest, render_control::*};
#[test]
fn canonical_comparison_grouped_records_keep_output_and_independent_payload() {
    let original = value();
    let mut work = RenderWorkV1::new(control(), 1_000_000).unwrap();
    let bytes = wire_write::encode(&original, 1_000_000, &mut work).unwrap();
    let sequence = wire_write::sequence(&original, bytes.len() as u64, &mut work).unwrap();
    assert_eq!(sequence.iter().collect::<Vec<_>>(), bytes);
    let mut other = value();
    other.text.push_str("late");
    assert!(!wire_compare::equal(&original, &other, 1_000_000, &mut work).unwrap());
    assert!(matches!(
        wire_write::sequence(&original, bytes.len() as u64 - 1, &mut work),
        Err(E::Limit)
    ));
    // A custom semantic writer is not a generated record; default delegation
    // must still reject its actual invalid late Digest.
    assert!(matches!(
        wire_compare::equal(
            &Digest("0".repeat(64)),
            &Digest("invalid".into()),
            1_000_000,
            &mut work
        ),
        Err(E::Encoding)
    ));
}
#[test]
fn canonical_comparison_grouped_prefix_falls_back_across_atom_boundaries() {
    let mut work = RenderWorkV1::new(control(), 1_000_000).unwrap();
    let mut grouped = Sequence::new(100);
    let mut ordinary = Sequence::new(100);
    static NAME: &str = "field";
    const SIZE: u64 = wire_write::Writer::field_bytes("field");
    grouped
        .push(
            Atom::RecordField {
                name: NAME,
                bytes: SIZE,
                comma: true,
            },
            &mut work,
        )
        .unwrap();
    grouped.push(Atom::Text("payload"), &mut work).unwrap();
    ordinary.push(Atom::Raw(b","), &mut work).unwrap();
    ordinary
        .push(
            Atom::Field {
                name: NAME,
                bytes: SIZE,
            },
            &mut work,
        )
        .unwrap();
    ordinary.push(Atom::Raw(b":"), &mut work).unwrap();
    ordinary.push(Atom::Text("payload"), &mut work).unwrap();
    let mut a = grouped.iter();
    let mut b = ordinary.iter();
    assert!(!a.skip_same_field(&mut b));
    assert_eq!(a.collect::<Vec<_>>(), b.collect::<Vec<_>>());
    let mut other = Sequence::new(100);
    other
        .push(
            Atom::RecordField {
                name: NAME,
                bytes: SIZE,
                comma: true,
            },
            &mut work,
        )
        .unwrap();
    other.push(Atom::Text("different"), &mut work).unwrap();
    let mut a = grouped.iter();
    let mut b = other.iter();
    assert!(a.skip_same_field(&mut b));
    assert!(!a.skip_same_field(&mut b));
    assert_ne!(a.collect::<Vec<_>>(), b.collect::<Vec<_>>());
}
