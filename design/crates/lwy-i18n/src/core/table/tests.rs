use super::*;

fn catalog(json: &str) -> Catalog {
    Catalog::parse(json).unwrap()
}

#[test]
fn keys_follow_namespace_or_apple_keys_and_have_one_owner() {
    let a = catalog(
        r#"{"version":2,"source":"en","languages":["en"],"namespace":"n",
                "strings":{"x":{"en":"X","apple":["old.x","older.x"]},"y":{"en":"Y"}}}"#,
    );
    let mut t = Table::new("en", &["en".to_owned()]);
    t.extend(&a, "a.json", Keying::Apple).unwrap();
    let keys: Vec<&str> = t.rows.iter().map(|r| r.key.as_str()).collect();
    assert_eq!(keys, ["old.x", "older.x", "n.y"]);
    let mut c = Table::new("en", &["en".to_owned()]);
    c.extend(&a, "a.json", Keying::Catalog).unwrap();
    assert_eq!(c.rows[0].key, "n.x");
    let err = c.extend(&a, "b.json", Keying::Catalog).unwrap_err();
    assert!(
        err[0].contains("key `n.x` has two owners: a.json and b.json"),
        "{err:?}"
    );
}

#[test]
fn one_output_has_one_language_set() {
    let a = catalog(
        r#"{"version":2,"source":"en","languages":["en","zh-Hans"],"strings":{"x":{"en":"X","zh-Hans":"甲"}}}"#,
    );
    let mut t = Table::new("en", &["en".to_owned()]);
    let err = t.extend(&a, "a.json", Keying::Catalog).unwrap_err();
    assert!(
        err[0].contains("languages en, zh-Hans (en first) differ"),
        "{err:?}"
    );
}
