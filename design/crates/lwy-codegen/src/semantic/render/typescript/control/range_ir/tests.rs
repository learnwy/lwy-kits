use super::*;
#[test]
fn wide_unsigned_and_signed_bounds_never_narrow_to_host_number() {
    let unsigned = domain(ScalarKind::UInt64).unwrap();
    assert_eq!(unsigned.lower, 0);
    assert_eq!(unsigned.upper, 18_446_744_073_709_551_615);
    assert_eq!(unsigned.bits, 64);
    let signed = domain(ScalarKind::Int64).unwrap();
    assert_eq!(signed.lower, -9_223_372_036_854_775_808);
    assert_eq!(signed.upper, 9_223_372_036_854_775_807);
    assert!(domain(ScalarKind::BigInt).is_none());
    assert!(domain(ScalarKind::Float64).is_none());
}
