use super::*;

#[test]
fn literal_forms_cover_each_quote_style() {
    let [single, double, back] = literal_forms("It's \"fine\"");
    assert_eq!(single, r#"'It\'s "fine"'"#);
    assert_eq!(double, r#""It's \"fine\"""#);
    assert_eq!(back, "`It's \"fine\"`");
}

#[test]
fn member_names_match_whole_identifiers() {
    assert!(names_member("Text(LwyStrings.menuQuit)", "menuQuit"));
    assert!(!names_member("Text(LwyStrings.menuQuitAll)", "menuQuit"));
    assert!(names_member("x.menuQuit\n", "menuQuit"));
}

#[test]
fn duplicate_values_flags_tuples_repeated_across_catalogs() {
    let parse = |json: &str| crate::Catalog::parse(json).unwrap();
    let make = |path: &str, key: &str, en: &str, zh: &str| crate::project::WebCatalog {
        path: path.into(),
        catalog: parse(&format!(
            r#"{{"version":2,"source":"en","languages":["en","zh-Hans"],"strings":{{"{key}":{{"en":"{en}","zh-Hans":"{zh}"}}}}}}"#
        )),
        sources: Vec::new(),
    };
    let plan = Plan {
        web: vec![
            make("a.strings.json", "cancel", "Cancel", "取消"),
            make("b.strings.json", "close", "Cancel", "取消"),
            make("c.strings.json", "dismiss", "Cancel", "取消"),
            make("d.strings.json", "unique", "Save", "保存"),
        ],
        ..Plan::default()
    };
    let findings = duplicate_values(&plan, 3);
    assert_eq!(findings.len(), 1);
    assert!(
        findings[0]
            .to_string()
            .contains("repeated across 3 catalogs")
    );
}
