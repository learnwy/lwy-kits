use super::validate::valid_hex;
use super::*;
use serde_json::json;

#[test]
fn embedded_tokens_are_valid_and_keep_the_console_values() {
    let tokens = Tokens::parse(EMBEDDED).unwrap();
    assert_eq!(tokens.default_palette, "cobalt");
    // Viewers have these palettes saved as their preference; each must keep existing. A new
    // palette is a legitimate addition, so the list is not pinned.
    let palettes: Vec<_> = tokens.palettes().collect();
    for saved in ["cobalt", "plum", "slate", "tide"] {
        assert!(palettes.contains(&saved), "palette {saved} is missing");
    }
    assert_eq!(tokens.resolve("bg", Mode::Light, "cobalt"), Some("#f5f6f8"));
    assert_eq!(
        tokens.resolve("panel", Mode::Light, "plum"),
        Some("#ffffff")
    );
    assert_eq!(
        tokens.resolve("accent", Mode::Light, "cobalt"),
        Some("#046dff")
    );
    assert_eq!(
        tokens.resolve("accent", Mode::Dark, "tide"),
        Some("#56cccc")
    );
    // Two references deep: sidebar-active-bg → accent-soft → the palette's soft accent.
    assert_eq!(
        tokens.resolve("sidebar-active-bg", Mode::Dark, "plum"),
        Some("#332541")
    );
    assert_eq!(
        tokens.resolve("sidebar", Mode::Dark, "slate"),
        Some("#151b24")
    );
    assert_eq!(tokens.resolve("nope", Mode::Light, "cobalt"), None);
    assert_eq!(tokens.resolve("bg", Mode::Light, "nope"), None);
    // The code-block roles follow the palette's soft accent and the body text.
    assert_eq!(
        tokens.resolve("code-bg", Mode::Dark, "plum"),
        tokens.resolve("accent-soft", Mode::Dark, "plum")
    );
    assert_eq!(
        tokens.resolve("code-fg", Mode::Light, "tide"),
        tokens.resolve("fg", Mode::Light, "tide")
    );
    // The surfaces every client paints and the text/status pairs the contrast gate checks.
    let roles: Vec<&str> = tokens.roles().collect();
    for required in [
        "bg",
        "panel",
        "border",
        "sidebar",
        "fg",
        "fg-muted",
        "accent",
        "accent-fg",
        "ok",
        "ok-soft",
        "warn",
        "warn-soft",
        "crit",
        "crit-soft",
        "info",
        "info-soft",
        "code-fg",
        "code-bg",
    ] {
        assert!(roles.contains(&required), "role `{required}` is missing");
    }
    for role in tokens.roles() {
        for mode in Mode::ALL {
            for palette in tokens.palettes() {
                let hex = tokens.resolve(role, mode, palette).unwrap();
                assert!(valid_hex(hex), "{role} {mode:?} {palette}: {hex}");
            }
        }
    }
}

fn with(mutate: impl FnOnce(&mut serde_json::Value)) -> Result<Tokens, TokensError> {
    let mut doc: serde_json::Value = serde_json::from_str(EMBEDDED).unwrap();
    mutate(&mut doc);
    Tokens::parse(&doc.to_string())
}

#[test]
fn rejects_malformed_hex() {
    for bad in ["#fff", "#12345", "#gggggg", "#1234567"] {
        let err = with(|doc| doc["semantic"]["light"]["bg"] = bad.into()).unwrap_err();
        assert!(
            matches!(&err, TokensError::InvalidColor { at, .. } if at == "semantic.light.bg"),
            "{bad}: {err}"
        );
    }
    let err = with(|doc| doc["primitive"]["color"]["white"] = "white".into()).unwrap_err();
    assert!(matches!(err, TokensError::InvalidColor { .. }));
    assert!(with(|doc| doc["semantic"]["light"]["bg"] = "#F5F6F8cc".into()).is_ok());
}

#[test]
fn rejects_unknown_reference_form() {
    let err = with(|doc| doc["semantic"]["light"]["bg"] = "theme.bg".into()).unwrap_err();
    assert!(matches!(err, TokensError::InvalidColor { .. }));
}

#[test]
fn rejects_unresolved_references() {
    let err = with(|doc| doc["semantic"]["dark"]["bg"] = "color.nope".into()).unwrap_err();
    assert!(matches!(err, TokensError::UnknownPrimitive { name, .. } if name == "nope"));
    let err = with(|doc| doc["semantic"]["dark"]["bg"] = "role.nope".into()).unwrap_err();
    assert!(matches!(err, TokensError::UnknownRole { name, .. } if name == "nope"));
    let err = with(|doc| doc["semantic"]["dark"]["bg"] = "palette.nope".into()).unwrap_err();
    assert!(matches!(err, TokensError::UnknownPaletteKey { key, .. } if key == "nope"));
    let err = with(|doc| {
        doc["palette"]["tide"]["accent"]["light"] = "color.nope".into();
    })
    .unwrap_err();
    assert!(matches!(err, TokensError::UnknownPrimitive { .. }));
}

#[test]
fn rejects_role_cycles() {
    // sidebar-fg → fg-muted → sidebar-fg.
    let err = with(|doc| {
        doc["semantic"]["light"]["fg-muted"] = "role.sidebar-fg".into();
    })
    .unwrap_err();
    assert!(matches!(err, TokensError::Cycle { mode: "light", .. }));
    let err = with(|doc| doc["semantic"]["dark"]["bg"] = "role.bg".into()).unwrap_err();
    assert!(matches!(err, TokensError::Cycle { mode: "dark", role } if role == "bg"));
}

#[test]
fn rejects_palette_without_every_mode_or_key() {
    let err = with(|doc| {
        doc["palette"]["plum"]["accent"]
            .as_object_mut()
            .unwrap()
            .remove("dark");
    })
    .unwrap_err();
    assert!(matches!(
        err,
        TokensError::MissingPaletteMode { palette, key, mode: "dark" }
            if palette == "plum" && key == "accent"
    ));
    let err = with(|doc| {
        doc["palette"]["slate"]
            .as_object_mut()
            .unwrap()
            .remove("accent-soft");
    })
    .unwrap_err();
    assert!(matches!(
        err,
        TokensError::MissingPaletteKey { palette, key } if palette == "slate" && key == "accent-soft"
    ));
}

#[test]
fn rejects_palette_values_that_depend_on_a_mode() {
    let err = with(|doc| {
        doc["palette"]["cobalt"]["accent"]["light"] = "role.bg".into();
    })
    .unwrap_err();
    assert!(matches!(err, TokensError::ReferenceNotAllowed { .. }));
    let err = with(|doc| {
        doc["semantic"]["light"]["shadow"][0]["color"] = "palette.accent".into();
    })
    .unwrap_err();
    assert!(matches!(err, TokensError::ReferenceNotAllowed { .. }));
}

#[test]
fn rejects_an_elevation_defined_in_only_one_mode_or_with_a_bad_layer() {
    let err = with(|doc| {
        doc["semantic"]["dark"]["elevation"]
            .as_object_mut()
            .unwrap()
            .remove("dialog");
    })
    .unwrap_err();
    assert!(matches!(
        err,
        TokensError::MissingRole { role, mode: "dark" } if role == "elevation.dialog"
    ));
    let err = with(|doc| doc["semantic"]["light"]["elevation"]["popover"][0]["opacity"] = 2.into())
        .unwrap_err();
    assert!(matches!(
        err,
        TokensError::InvalidOpacity { at, .. } if at == "semantic.light.elevation.popover[0]"
    ));
}

#[test]
fn rejects_role_defined_in_only_one_mode() {
    let err = with(|doc| {
        doc["semantic"]["dark"]
            .as_object_mut()
            .unwrap()
            .remove("info-soft");
    })
    .unwrap_err();
    assert!(matches!(
        err,
        TokensError::MissingRole { role, mode: "dark" } if role == "info-soft"
    ));
    let err = with(|doc| doc["semantic"]["light"]["extra"] = "#000000".into()).unwrap_err();
    assert!(matches!(
        err,
        TokensError::MissingRole { role, mode: "dark" } if role == "extra"
    ));
    let err = with(|doc| {
        doc["semantic"].as_object_mut().unwrap().remove("dark");
    })
    .unwrap_err();
    assert!(matches!(err, TokensError::MissingMode("dark")));
}

#[test]
fn rejects_unknown_default_palette_bad_lengths_and_names() {
    let err = with(|doc| doc["defaultPalette"] = "ocean".into()).unwrap_err();
    assert!(matches!(err, TokensError::UnknownDefaultPalette(p) if p == "ocean"));
    let err = with(|doc| doc["primitive"]["space"]["3"] = "0.75rem".into()).unwrap_err();
    assert!(matches!(err, TokensError::InvalidLength { .. }));
    let err = with(|doc| doc["primitive"]["font-size"]["2"] = "0.7em".into()).unwrap_err();
    assert!(matches!(err, TokensError::InvalidLength { at, .. } if at == "primitive.font-size.2"));
    let err =
        with(|doc| doc["primitive"]["font-size-display"]["title"] = "1.1rem".into()).unwrap_err();
    assert!(
        matches!(err, TokensError::InvalidLength { at, .. } if at == "primitive.font-size-display.title")
    );
    // A display name that is a number would shadow `--font-size-<step>`.
    let err = with(|doc| doc["primitive"]["font-size-display"]["4"] = "18px".into()).unwrap_err();
    assert!(matches!(err, TokensError::InvalidName(n) if n == "4"));
    let err = with(|doc| doc["primitive"]["radius"]["Large"] = "12px".into()).unwrap_err();
    assert!(matches!(err, TokensError::InvalidName(n) if n == "Large"));
    let err = with(|doc| {
        doc["semantic"]["dark"]["shadow"][1] =
            json!({ "offsetX": 0, "offsetY": 1, "blur": 3, "color": "#000000", "opacity": 2.0 });
    })
    .unwrap_err();
    assert!(matches!(err, TokensError::InvalidOpacity { .. }));
}
