use super::*;

#[test]
fn keeps_source_order_and_rejects_repeated_members() {
    let o: Ordered<u8> = serde_json::from_str(r#"{"b":1,"a":2,"c":3}"#).unwrap();
    let keys: Vec<&str> = o.0.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(keys, ["b", "a", "c"]);
    let err = serde_json::from_str::<Ordered<u8>>(r#"{"a":1,"a":2}"#).unwrap_err();
    assert!(err.to_string().contains("duplicate key `a`"), "{err}");
}
