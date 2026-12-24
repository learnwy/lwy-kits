use super::*;
use crate::core::manifest::Manifest;

fn config() -> Titles {
    Manifest::parse("[[titles]]\nsources = [\"packages/*/package.toml\"]\n")
        .unwrap()
        .titles
        .remove(0)
}

#[test]
fn reads_feature_titles() {
    let toml = r#"
            id = "pkg"
            [[features]]
            id = "activity"
            title = { en = "Activity", zh-Hans = "活动" }
            [[features]]
            id = "entities/skill"
            title = { en = "Skills", zh-Hans = "技能" }
            [[features]]
            id = "untitled"
        "#;
    let rows = title_rows(&config(), toml, "a/package.toml").unwrap();
    let keys: Vec<&str> = rows.iter().map(|r| r.key.as_str()).collect();
    assert_eq!(keys, ["feature.activity", "feature.entities/skill"]);
    assert_eq!(rows[0].text("zh-Hans"), "活动");
    assert!(rows[0].keep, "titles are read at run time, never unused");
}

#[test]
fn rejects_incomplete_or_unlisted_title_languages() {
    let toml = "[[features]]\nid = \"a\"\ntitle = { en = \"A\", fr = \"A\" }\n";
    let err = title_rows(&config(), toml, "p.toml").unwrap_err();
    assert_eq!(err.len(), 2, "{err:?}");
    assert!(err[0].contains("`feature.a` has no `zh-Hans` text"));
    assert!(err[1].contains("unlisted language `fr`"));
}

#[test]
fn a_title_key_has_one_owner() {
    let c = config();
    let toml = "[[features]]\nid = \"a\"\ntitle = { en = \"A\", zh-Hans = \"甲\" }\n";
    let mut table = Table::new("en", &c.languages);
    let rows = title_rows(&c, toml, "one.toml").unwrap();
    extend_with_titles(&mut table, &c, rows).unwrap();
    let again = title_rows(&c, toml, "two.toml").unwrap();
    let err = extend_with_titles(&mut table, &c, again).unwrap_err();
    assert!(
        err[0].contains("two owners: one.toml and two.toml"),
        "{err:?}"
    );
}
