use super::*;

#[test]
fn the_documented_example_parses() {
    let doc = include_str!("../manifest.rs")
        .lines()
        .skip_while(|l| !l.starts_with("//! ```toml"))
        .skip(1)
        .take_while(|l| !l.starts_with("//! ```"))
        .map(|l| l.strip_prefix("//! ").unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n");
    let m = Manifest::parse(&doc).unwrap();
    assert_eq!(m.web.len(), 1);
    assert_eq!(m.web[0].runtime, "@learnwy/presentation");
    assert_eq!(m.web[0].single[0].prefix, "shell");
    assert_eq!(m.web[0].single[0].order, ["group"]);
    assert_eq!(m.apple[0].swift_type, "LwyStrings");
    assert_eq!(
        m.apple[0].aliases["menuBarManager.title"],
        "feature.menu-bar-manager"
    );
    assert_eq!(m.apple[0].shared, ["design/strings.json"]);
    assert_eq!(m.apple[0].infoplist.len(), 1);
    assert_eq!(m.kit[0].swift_type, "LwyKitStringKey");
    assert_eq!(m.titles[0].key, "feature.{id}");
    assert_eq!(m.allow[0].class, AllowClass::Content);
    assert_eq!(m.audit.include.len(), 1);
}

#[test]
fn defaults_and_rejections() {
    let m = Manifest::parse("").unwrap();
    assert_eq!(m.audit.include, ["**"]);
    assert!(m.web.is_empty() && m.apple.is_empty());
    assert!(Manifest::parse("[[web]]\ncatalog = []\n").is_err());
    let bad_class = "[[allow]]\npaths = [\"a\"]\nclass = \"misc\"\nreason = \"x\"\n";
    assert!(Manifest::parse(bad_class).is_err());
    let single = "[[web]]\n[[web.single]]\ncatalog = \"a.json\"\noutput = \"a.ts\"\nprefix = \"a\"\nsummary = \"A\"\n";
    let m = Manifest::parse(single).unwrap();
    assert_eq!(m.web[0].single[0].command, "make i18n");
}
