use super::*;
use crate::core::table::{Row, Table};
use crate::render::render_xcstrings::{apple_format, render_xcstrings};

fn params() -> Vec<(String, ParamKind)> {
    vec![
        ("n".to_owned(), ParamKind::Int),
        ("dir".to_owned(), ParamKind::String),
    ]
}

#[test]
fn a_block_is_a_named_substitution_with_the_selector_as_arg() {
    let text = "{n, plural, one {# file} other {# files (100%)}} in {dir}";
    assert_eq!(apple_format(text, &params()), "%#@n@ in %2$@");
    let rendered = render(text, &params());
    let json: serde_json::Value =
        serde_json::from_str(&format!("{{\"x\" : 0{rendered}}}")).expect("valid JSON");
    let n = &json["substitutions"]["n"];
    assert_eq!(n["argNum"], 1);
    assert_eq!(n["formatSpecifier"], "lld");
    let plural = &n["variations"]["plural"];
    assert_eq!(plural["one"]["stringUnit"]["value"], "%arg file");
    assert_eq!(plural["other"]["stringUnit"]["value"], "%arg files (100%%)");
    assert_eq!(render("{dir} only", &params()), "");
}

#[test]
fn a_repeated_selector_gets_a_second_name() {
    let text = "{n, plural, other {#}} / {n, plural, one {one} other {many}}";
    assert_eq!(apple_format(text, &params()), "%#@n@ / %#@n_2@");
    assert!(render(text, &params()).contains("\"n_2\" : {"));
}

#[test]
fn the_whole_catalog_with_a_plural_row_is_valid_json() {
    let mut t = Table::new("en", &["en".to_owned(), "zh-Hans".to_owned()]);
    t.rows.push(Row {
        key: "files".into(),
        texts: vec![
            (
                "en".into(),
                "{n, plural, one {# file} other {# files}}".into(),
            ),
            ("zh-Hans".into(), "{n, plural, other {# 个文件}}".into()),
        ],
        params: vec![("n".into(), ParamKind::Int)],
        note: None,
        keep: false,
        origin: "t".into(),
    });
    let json: serde_json::Value = serde_json::from_str(&render_xcstrings(&t)).expect("valid JSON");
    let zh = &json["strings"]["files"]["localizations"]["zh-Hans"];
    assert_eq!(zh["stringUnit"]["value"], "%#@n@");
    assert_eq!(
        zh["substitutions"]["n"]["variations"]["plural"]["other"]["stringUnit"]["value"],
        "%arg 个文件"
    );
}
