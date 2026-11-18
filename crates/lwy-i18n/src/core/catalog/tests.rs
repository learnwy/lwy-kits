use super::*;

fn doc(strings: &str) -> String {
    format!(r#"{{"version":2,"source":"en","languages":["en","zh-Hans"],"strings":{{{strings}}}}}"#)
}

fn errors(json: &str) -> Vec<String> {
    Catalog::parse(json)
        .expect_err("the catalog must be rejected")
        .0
        .iter()
        .map(ToString::to_string)
        .collect()
}

fn one_error(json: &str) -> String {
    let all = errors(json);
    assert_eq!(all.len(), 1, "{all:#?}");
    all.into_iter().next().unwrap_or_default()
}

#[test]
fn version_1_parses_as_version_2_and_keeps_order() {
    let c = Catalog::parse(
        r#"{"version":1,"source":"en","languages":["en","zh-Hans"],
            "strings":{"b.x":{"zh-Hans":"乙","en":"B"},"a.x":{"en":"A","zh-Hans":"甲"}}}"#,
    )
    .unwrap();
    assert_eq!(c.version, 1);
    let ids: Vec<&str> = c.entries.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(ids, ["b.x", "a.x"]);
    // Texts follow the catalog's language order, not the member order.
    assert_eq!(c.entries[0].texts[0], ("en".into(), "B".into()));
    assert_eq!(c.entries[0].text("zh-Hans"), "乙");
}

#[test]
fn version_2_fields() {
    let c = Catalog::parse(
        r#"{"version":2,"source":"en","languages":["en","zh-Hans"],"namespace":"tools",
            "export":"toolMessages","include":["a.strings.json"],
            "strings":{"copy":{"en":"Copy {n} of {name}","zh-Hans":"复制 {name} 的 {n} 项",
              "params":{"n":"int","name":"string"},"note":"button","apple":["x.copy","y.copy"],
              "keep":true}}}"#,
    )
    .unwrap();
    let e = &c.entries[0];
    assert_eq!(c.key(e), "tools.copy");
    assert_eq!(c.export.as_deref(), Some("toolMessages"));
    assert_eq!(c.include, ["a.strings.json"]);
    assert_eq!(
        e.params,
        [
            ("n".into(), ParamKind::Int),
            ("name".into(), ParamKind::String)
        ]
    );
    assert_eq!(e.note.as_deref(), Some("button"));
    assert_eq!(e.apple, ["x.copy", "y.copy"]);
    assert!(e.keep);
}

#[test]
fn undeclared_placeholders_are_strings() {
    let c = Catalog::parse(&doc(r#""k":{"en":"{a} and {b}","zh-Hans":"{b} 和 {a}"}"#)).unwrap();
    assert_eq!(
        c.entries[0].params,
        [
            ("a".into(), ParamKind::String),
            ("b".into(), ParamKind::String)
        ]
    );
}

#[test]
fn rejects_unsupported_version_unlisted_source_and_duplicate_language() {
    let all = errors(r#"{"version":3,"source":"fr","languages":["en","en"],"strings":{}}"#);
    assert_eq!(all.len(), 3, "{all:#?}");
    assert!(all[0].contains("unsupported version 3"));
    assert!(all[1].contains("`fr` is not in `languages`"));
    assert!(all[2].contains("`en` is listed twice"));
}

#[test]
fn rejects_unknown_top_level_fields_and_repeated_keys() {
    assert!(
        one_error(
            &doc(r#""k":{"en":"a","zh-Hans":"b"}"#)
                .replace("\"strings\"", "\"extra\":1,\"strings\"")
        )
        .contains("unknown field `extra`")
    );
    assert!(
        one_error(&doc(
            r#""k":{"en":"a","zh-Hans":"b"},"k":{"en":"a","zh-Hans":"b"}"#
        ))
        .contains("duplicate key `k`")
    );
}

#[test]
fn completeness_every_key_carries_every_language() {
    let e = one_error(&doc(r#""k":{"en":"Only English"}"#));
    assert!(e.contains("key `k` has no `zh-Hans` text"), "{e}");
}

#[test]
fn rejects_empty_text_once() {
    let e = one_error(&doc(r#""k":{"en":"x","zh-Hans":"  "}"#));
    assert!(e.contains("empty `zh-Hans` text"), "{e}");
}

#[test]
fn rejects_unlisted_language_and_non_string_text() {
    assert!(
        one_error(&doc(r#""k":{"en":"x","zh-Hans":"y","fr":"z"}"#))
            .contains("`fr`, which is neither")
    );
    assert!(one_error(&doc(r#""k":{"en":"x","zh-Hans":3}"#)).contains("`text` must be a string"));
}

#[test]
fn key_format() {
    assert!(
        one_error(&doc(r#""Bad_Key":{"en":"x","zh-Hans":"y"}"#))
            .contains("key `Bad_Key` does not match")
    );
    let ok = Catalog::parse(&doc(r#""feature.entities/skill":{"en":"x","zh-Hans":"y"}"#));
    assert!(ok.is_ok());
    let ns = r#"{"version":2,"source":"en","languages":["en"],"namespace":"Bad","strings":{}}"#;
    assert!(one_error(ns).contains("namespace `Bad`"));
    let ex = r#"{"version":2,"source":"en","languages":["en"],"export":"a-b","strings":{}}"#;
    assert!(one_error(ex).contains("export `a-b` is not an identifier"));
}

#[test]
fn placeholder_parity() {
    let e = one_error(&doc(r#""k":{"en":"{count} items","zh-Hans":"{n} 项"}"#));
    assert!(
        e.contains("`zh-Hans` uses {n} but the source text uses {count}"),
        "{e}"
    );
    let e = one_error(&doc(r#""k":{"en":"{a} {b}","zh-Hans":"{a}"}"#));
    assert!(
        e.contains("uses {a} but the source text uses {a, b}"),
        "{e}"
    );
}

#[test]
fn doubled_braces_are_literal_and_stray_braces_are_rejected() {
    let c = Catalog::parse(&doc(
        r#""k":{"en":"{{literal}} {x}","zh-Hans":"{{字面}} {x}"}"#,
    ))
    .unwrap();
    assert_eq!(c.entries[0].params, [("x".into(), ParamKind::String)]);
    let e = one_error(&doc(r#""k":{"en":"a } b","zh-Hans":"a }} b"}"#));
    assert!(e.contains("`en`: unmatched `}`"), "{e}");
    let e = one_error(&doc(r#""k":{"en":"ok","zh-Hans":"{ 坏"}"#));
    assert!(e.contains("`zh-Hans`: unmatched `{`"), "{e}");
}

#[test]
fn params_must_match_the_placeholders_and_have_known_types() {
    let e = one_error(&doc(
        r#""k":{"en":"{a}","zh-Hans":"{a}","params":{"b":"int"}}"#,
    ));
    assert!(
        e.contains("`params` declares {b} but the text uses {a}"),
        "{e}"
    );
    let e = one_error(&doc(
        r#""k":{"en":"{a}","zh-Hans":"{a}","params":{"a":"float"}}"#,
    ));
    assert!(e.contains("parameter `a` has type `float`"), "{e}");
    let e = one_error(&doc(r#""k":{"en":"x","zh-Hans":"y","params":[]}"#));
    assert!(e.contains("`params` must be an object"), "{e}");
}

#[test]
fn metadata_field_types() {
    assert!(
        one_error(&doc(r#""k":{"en":"x","zh-Hans":"y","keep":"yes"}"#))
            .contains("`keep` must be a boolean")
    );
    assert!(
        one_error(&doc(r#""k":{"en":"x","zh-Hans":"y","note":1}"#))
            .contains("`note` must be a string")
    );
    assert!(
        one_error(&doc(r#""k":{"en":"x","zh-Hans":"y","apple":[1]}"#))
            .contains("`apple` must be a string or an array")
    );
}

#[test]
fn a_plural_selector_is_an_int_and_a_translation_may_use_other_alone() {
    let c = Catalog::parse(&doc(
        r#""files":{"en":"{n, plural, one {# file} other {# files}} in {dir}",
                    "zh-Hans":"{dir} 中有 {n, plural, other {# 个文件}}"}"#,
    ))
    .unwrap();
    assert_eq!(
        c.entries[0].params,
        [
            ("n".into(), ParamKind::Int),
            ("dir".into(), ParamKind::String)
        ]
    );
    let e = one_error(&doc(
        r#""k":{"en":"{n, plural, other {#}}","zh-Hans":"{n, plural, other {#}}",
               "params":{"n":"string"}}"#,
    ));
    assert!(e.contains("`n` selects a plural form"), "{e}");
    let e = one_error(&doc(
        r#""k":{"en":"{n, plural, one {#}}","zh-Hans":"{n, plural, other {#}}"}"#,
    ));
    assert!(e.contains("has no `other` branch"), "{e}");
}

#[test]
fn reports_every_problem_not_the_first() {
    let all = errors(&doc(r#""a":{"en":"x"},"b":{"en":"y","zh-Hans":""}"#));
    assert_eq!(all.len(), 2, "{all:#?}");
}
