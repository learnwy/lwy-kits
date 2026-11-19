//! Size-only preparation keeps canonical validation without output allocation.
use super::wire_materialization_tests::{control, value};
use super::super::super::{TargetResourceReadErrorV1 as E, kernel::Kernel};
use super::super::wire::Wire;
use crate::semantic::{
    graph::{Digest, Revision},
    render_control::RenderWorkV1,
};

fn assert_length<T: Wire>(value: &T) {
    let mut work = RenderWorkV1::new(control(), 10_000_000).unwrap();
    let mut k = Kernel {
        work: &mut work,
        bytes: 1_000_000,
    };
    let bytes = k.key(value).unwrap();
    k.bytes = bytes.len() as u64;
    assert_eq!(k.encoded_len(value).unwrap(), bytes.len());
    k.bytes -= 1;
    assert!(matches!(k.encoded_len(value), Err(E::Limit)));
}

#[test]
fn preparation_byte_work_size_preserves_canonical_bytes_and_exact_ceiling() {
    assert_length(&value());
    assert_length(&vec![None, Some(vec![]), Some(vec![String::new()])]);
    assert_length(&vec![0u64, 9, 10, u64::MAX]);
    assert_length(&vec![i32::MIN, -1, 0, i32::MAX]);
    assert_length(&"\"\\/\r\n\t\0漢😀".to_owned());
}

#[test]
fn preparation_byte_work_size_rejects_late_invalid_content() {
    let mut revisions = vec![Revision {
        component: "fixture".into(),
        major: 1,
        minor: 0,
        patch: 0,
        content: Digest("a".repeat(64)),
    }];
    revisions.push(Revision {
        component: "late".into(),
        major: 1,
        minor: 0,
        patch: 0,
        content: Digest(format!("{}G", "a".repeat(63))),
    });
    let mut work = RenderWorkV1::new(control(), 1_000_000).unwrap();
    let mut k = Kernel {
        work: &mut work,
        bytes: 1_000_000,
    };
    assert!(matches!(k.key(&revisions), Err(E::Encoding)));
    assert!(matches!(k.encoded_len(&revisions), Err(E::Encoding)));
}

#[test]
fn preparation_byte_work_size_fits_without_a_second_byte_traversal() {
    let input = "x".repeat(8192);
    let budget = 16_384;
    let mut work = RenderWorkV1::new(control(), budget).unwrap();
    let mut k = Kernel {
        work: &mut work,
        bytes: 10_000,
    };
    assert_eq!(k.encoded_len(&input).unwrap(), input.len() + 2);
    assert!(k.performed() < budget);
    let mut work = RenderWorkV1::new(control(), budget).unwrap();
    let mut k = Kernel {
        work: &mut work,
        bytes: 10_000,
    };
    assert!(matches!(k.key(&input), Err(E::Limit)));
}
