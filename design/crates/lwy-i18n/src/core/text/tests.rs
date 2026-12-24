use super::*;

#[test]
fn segments_split_placeholders_and_reduce_doubled_braces() {
    assert_eq!(
        segments("{count} of {{all}} {n_2}").unwrap(),
        vec![
            Segment::Placeholder("count"),
            Segment::Literal(" of {all} ".into()),
            Segment::Placeholder("n_2"),
        ]
    );
    assert_eq!(
        segments("plain").unwrap(),
        vec![Segment::Literal("plain".into())]
    );
    assert_eq!(segments("").unwrap(), vec![]);
}

#[test]
fn segments_reject_stray_braces_and_bad_names() {
    assert_eq!(segments("a { b"), Err(PlaceholderError::UnmatchedOpen(2)));
    assert_eq!(
        segments("a {b {c}"),
        Err(PlaceholderError::UnmatchedOpen(2))
    );
    assert_eq!(segments("a } b"), Err(PlaceholderError::UnmatchedClose(2)));
    assert_eq!(
        segments("{1x}"),
        Err(PlaceholderError::BadName("1x".into()))
    );
    assert_eq!(
        segments("{}"),
        Err(PlaceholderError::BadName(String::new()))
    );
    assert_eq!(
        segments("{a b}"),
        Err(PlaceholderError::BadName("a b".into()))
    );
}

#[test]
fn placeholders_are_unique_in_first_appearance_order() {
    assert_eq!(placeholders("{b} {a} {b}").unwrap(), vec!["b", "a"]);
}

#[test]
fn key_format() {
    for ok in [
        "a",
        "group.manage",
        "shell.conn.fingerprint-mismatch",
        "feature.entities/skill",
    ] {
        assert!(is_key(ok), "{ok}");
    }
    for bad in ["", "A.b", "1a", "a..b", "a.", "a_b", "a.b c", ".a", "a-"] {
        assert!(!is_key(bad), "{bad}");
    }
}

#[test]
fn cjk_ranges_cover_han_punctuation_and_fullwidth_but_not_kana_or_latin() {
    for c in ['中', '㐀', '豈', '\u{20000}', '\u{2FA1F}', '。', '（', '，'] {
        assert!(is_cjk(c), "{c:?}");
    }
    for c in ['a', 'é', 'あ', 'ア', '한', '—', '…'] {
        assert!(!is_cjk(c), "{c:?}");
    }
    assert!(has_cjk("lwy 管理"));
    assert!(!has_cjk("lwy Manager"));
}

#[test]
fn identifier_casing() {
    assert_eq!(lower_camel("shell.layout-hint"), "shellLayoutHint");
    assert_eq!(
        lower_camel("feature.entities/skill"),
        "featureEntitiesSkill"
    );
    assert_eq!(lower_camel("Workspace.Manage"), "workspaceManage");
    assert_eq!(upper_camel("shell"), "Shell");
    assert_eq!(upper_camel("group"), "Group");
    assert_eq!(upper_camel(""), "");
}
