use super::*;

fn row(key: &str, en: &str, zh: &str, params: &[(&str, ParamKind)]) -> Row {
    Row {
        key: key.into(),
        texts: vec![("en".into(), en.into()), ("zh-Hans".into(), zh.into())],
        params: params.iter().map(|(n, k)| ((*n).to_owned(), *k)).collect(),
        note: None,
        keep: false,
        origin: "t".into(),
    }
}

#[test]
fn xcode_order_is_case_insensitive_and_numeric() {
    let mut keys = vec!["b", "B2", "a10", "a9", "A1", "a.b", "aB"];
    keys.sort_by(|a, b| xcode_order(a, b));
    assert_eq!(keys, ["a.b", "A1", "a9", "a10", "aB", "b", "B2"]);
    assert_eq!(xcode_order("ab", "Ab"), "ab".cmp("Ab"));
    assert_eq!(xcode_order("bfsVisited", "bfsVisitedCount"), Ordering::Less);
}

#[test]
fn placeholders_become_positional_specifiers() {
    let p = [
        ("who".to_owned(), ParamKind::String),
        ("n".to_owned(), ParamKind::Int),
    ];
    assert_eq!(
        apple_format("{who} has {n} (100%)", &p),
        "%1$@ has %2$lld (100%%)"
    );
    assert_eq!(apple_format("{n} 个，{who}", &p), "%2$lld 个，%1$@");
    assert_eq!(apple_format("100% {{x}}", &[]), "100% {x}");
    let num = [("v".to_owned(), ParamKind::Number)];
    assert_eq!(apple_format("~{v}", &num), "~%1$@");
}

#[test]
fn renders_xcode_formatting() {
    let mut t = Table::new("en", &["zh-Hans".to_owned(), "en".to_owned()]);
    let mut first = row("menu.quit", "Quit", "退出", &[]);
    first.note = Some("Menu bar / item".into());
    t.rows.push(row(
        "conn.count",
        "{n} open",
        "{n} 个",
        &[("n", ParamKind::Int)],
    ));
    t.rows.push(first);
    let expected = r#"{
  "sourceLanguage" : "en",
  "strings" : {
    "conn.count" : {
      "extractionState" : "manual",
      "localizations" : {
        "en" : {
          "stringUnit" : {
            "state" : "translated",
            "value" : "%1$lld open"
          }
        },
        "zh-Hans" : {
          "stringUnit" : {
            "state" : "translated",
            "value" : "%1$lld 个"
          }
        }
      }
    },
    "menu.quit" : {
      "comment" : "Menu bar / item",
      "extractionState" : "manual",
      "localizations" : {
        "en" : {
          "stringUnit" : {
            "state" : "translated",
            "value" : "Quit"
          }
        },
        "zh-Hans" : {
          "stringUnit" : {
            "state" : "translated",
            "value" : "退出"
          }
        }
      }
    }
  },
  "version" : "1.0"
}
"#;
    assert_eq!(render_xcstrings(&t), expected);
    let parsed: serde_json::Value = serde_json::from_str(expected).unwrap();
    assert_eq!(parsed["strings"]["menu.quit"]["comment"], "Menu bar / item");
}

#[test]
fn empty_catalog_is_valid_json() {
    let text = render_xcstrings(&Table::new("en", &["en".to_owned()]));
    assert!(
        serde_json::from_str::<serde_json::Value>(&text).is_ok(),
        "{text}"
    );
}
