use super::*;

#[test]
fn embedded_icons_are_valid_and_keep_the_client_glyphs() {
    let icons = Icons::parse(EMBEDDED).unwrap();
    assert_eq!(icons.fallback, "feature");
    let glyph = |id: &str| icons.get(id).and_then(|i| i.glyph.as_deref());
    let sf = |id: &str| icons.get(id).and_then(|i| i.sf_symbol.as_deref());
    assert_eq!(glyph("atlas"), Some("map"));
    assert_eq!(glyph("feature"), Some("grid"));
    assert_eq!(sf("menu-bar"), Some("square.stack.3d.up"));
    assert_eq!(sf("warning"), Some("exclamationmark.triangle.fill"));
    // The Apple canteen feature's glyph, so it uses the vocabulary instead of a literal.
    assert_eq!(sf("canteen"), Some("fork.knife"));
    // Catalog icons whose Apple glyph was only a literal or a different id now carry the
    // symbol the Apple apps already draw for them, so nothing renders differently.
    assert_eq!(sf("history"), Some("doc.on.clipboard"));
    assert_eq!(sf("status"), Some("network"));
    assert_eq!(sf("messages"), Some("message"));
    assert_eq!(sf("reports"), Some("doc.text"));
    assert_eq!(sf("utilities"), Some("wrench.and.screwdriver"));
    assert_eq!(sf("feature"), Some("square.grid.2x2"));
    // The algorithm lab shows `learn` on every client (user decision 2026-10-11): the web
    // app's counterpart of books.vertical.
    assert_eq!(glyph("learn"), Some("library"));
    // The iPhone's Mac status draws the display-awake state with these (2026-10-16).
    assert_eq!(sf("sun"), Some("sun.max.fill"));
    assert_eq!(sf("moon"), Some("moon"));
    // The time-zone page's "Now" button draws `clock` in the browser too (2026-10-16), and
    // `cron` shares the drawing.
    assert_eq!(glyph("clock"), Some("clock"));
    assert_eq!(glyph("cron"), Some("clock"));
    // The Packages tools page shows `install` in the apps too (2026-10-16).
    assert_eq!(sf("install"), Some("shippingbox"));
    // An icon no renderer draws is dead vocabulary: every id needs at least one glyph.
    for icon in &icons.icons {
        assert!(
            icon.glyph.is_some() || icon.sf_symbol.is_some(),
            "`{}` has no glyph in any renderer",
            icon.id
        );
    }
}

fn with(mutate: impl FnOnce(&mut serde_json::Value)) -> Result<Icons, IconsError> {
    let mut doc: serde_json::Value = serde_json::from_str(EMBEDDED).unwrap();
    mutate(&mut doc);
    Icons::parse(&doc.to_string())
}

#[test]
fn rejects_malformed_and_duplicate_ids() {
    for bad in [
        "Menu",
        "menu_bar",
        "-menu",
        "menu-",
        "menu--bar",
        "2fa",
        "a-2b",
        "",
    ] {
        let err = with(|doc| doc["icons"][0]["id"] = bad.into()).unwrap_err();
        assert!(
            matches!(&err, IconsError::InvalidId(id) if id == bad),
            "{bad}: {err}"
        );
    }
    let err = with(|doc| doc["icons"][1]["id"] = "atlas".into()).unwrap_err();
    assert!(matches!(err, IconsError::DuplicateId(id) if id == "atlas"));
    assert!(with(|doc| doc["icons"][0]["id"] = "base64-v2".into()).is_ok());
}

#[test]
fn rejects_malformed_symbol_names_and_unknown_fields() {
    let err = with(|doc| doc["icons"][1]["sfSymbol"] = "Doc.On".into()).unwrap_err();
    assert!(matches!(err, IconsError::InvalidSfSymbol { .. }));
    let err = with(|doc| doc["icons"][1]["sfSymbol"] = "doc..on".into()).unwrap_err();
    assert!(matches!(err, IconsError::InvalidSfSymbol { .. }));
    let err = with(|doc| doc["icons"][0]["lucide"] = "Map".into()).unwrap_err();
    assert!(matches!(err, IconsError::Json(_)));
}

#[test]
fn glyph_references_resolve_and_every_drawing_is_used() {
    let err = with(|doc| {
        doc["icons"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|icon| icon["id"] == "atlas")
            .unwrap()["glyph"] = "atlas-map".into();
    })
    .unwrap_err();
    assert!(
        matches!(&err, IconsError::UnknownGlyph { id, glyph } if id == "atlas" && glyph == "atlas-map"),
        "{err}"
    );
    // `star` is the only icon drawing `star`; without it the drawing is dead.
    let err = with(|doc| {
        let icons = doc["icons"].as_array_mut().unwrap();
        icons.retain(|icon| icon["id"] != "star");
    })
    .unwrap_err();
    assert!(matches!(err, IconsError::UnusedGlyph(g) if g == "star"));
}

#[test]
fn drawings_are_path_data_only() {
    // The renderers write paths into string literals and attributes: no quote, tag, or script.
    for bad in [
        "",
        "L3 4",
        "M3 4' onload='x",
        "M3 4\"/><script>",
        "M3 4h1;",
        "M3 4\nh1",
    ] {
        let err = with(|doc| doc["glyphs"]["star"][0] = bad.into()).unwrap_err();
        assert!(
            matches!(&err, IconsError::InvalidGlyph(g) if g == "star"),
            "{bad:?}: {err}"
        );
    }
    let err = with(|doc| doc["glyphs"]["star"] = serde_json::json!([])).unwrap_err();
    assert!(matches!(err, IconsError::InvalidGlyph(g) if g == "star"));
    let err = with(|doc| {
        let glyphs = doc["glyphs"].as_object_mut().unwrap();
        let star = glyphs.remove("star").unwrap();
        glyphs.insert("Star".into(), star);
        doc["icons"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .filter(|icon| icon["id"] == "star")
            .for_each(|icon| icon["glyph"] = "Star".into());
    })
    .unwrap_err();
    assert!(matches!(err, IconsError::InvalidGlyph(g) if g == "Star"));
}

#[test]
fn rejects_a_fallback_the_browser_cannot_draw() {
    let err = with(|doc| doc["fallback"] = "nope".into()).unwrap_err();
    assert!(matches!(err, IconsError::InvalidFallback(f) if f == "nope"));
    let err = with(|doc| doc["fallback"] = "battery".into()).unwrap_err();
    assert!(matches!(err, IconsError::InvalidFallback(f) if f == "battery"));
}
