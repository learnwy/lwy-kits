use super::*;

#[test]
fn normalizes_spacing() {
    assert_eq!(normalize(" 1,2 , 3").unwrap(), "1, 2, 3");
}
