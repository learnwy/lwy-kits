use super::*;
use crate::lines_where;

#[test]
fn a_discarded_parse_error_fires_in_every_spelling() {
    for line in [
        "let cfg: ConfigFile = toml::from_str(&raw).unwrap_or_default();",
        "let meta: ProjectMeta = serde_yaml::from_str(&raw).ok()?;",
        "front.and_then(|f| serde_yaml::from_str(f).ok());",
        "serde_json::from_str::<Value>(&s).unwrap_or_else(|_| Value::Null)",
        "let v: State = serde_json::from_slice(&bytes).unwrap_or(State::EMPTY);",
    ] {
        assert!(fail_open_parse(line, ""), "{line}");
    }
    let chained = "let cfg: ConfigFile = toml::from_str(&raw)\n    .unwrap_or_default();\n";
    let hits = lines_where(chained, "x.rs", fail_open_parse);
    assert_eq!(hits, ["x.rs:2: .unwrap_or_default();"]);
}

#[test]
fn a_propagated_or_handled_parse_passes() {
    for line in [
        "let cfg: ConfigFile = toml::from_str(&raw).map_err(Error::Config)?;",
        "let v: Value = serde_json::from_str(&s)?;",
        "match serde_yaml::from_str::<Meta>(&raw) {",
        "let name = map.get(\"x\").ok();",
        "if let Some(h) = HeaderValue::from_str(t).ok() {",
    ] {
        assert!(!fail_open_parse(line, ""), "{line}");
    }
    // A discard on the next line of something that is not a parse.
    assert!(!fail_open_parse(".ok();", "let file = File::open(path)"));
}

#[test]
fn the_marker_with_a_reason_exempts() {
    let line = "let p: Payload = serde_json::from_str(input).ok()?;";
    assert!(!fail_open_parse(
        line,
        "// lwy:fail-open a hook payload that does not parse is not ours to act on"
    ));
    assert!(!fail_open_parse(
        &format!("{line} // lwy:fail-open optional payload"),
        ""
    ));
    assert!(fail_open_parse(&format!("{line} // lwy:fail-open"), ""));
}
