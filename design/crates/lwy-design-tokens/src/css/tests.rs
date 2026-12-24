use super::*;

#[test]
fn tokens_css_keeps_the_web_app_variable_names_and_cascade() {
    let tokens = crate::tokens();
    let css = render_tokens_css(tokens);
    assert_eq!(css, render_tokens_css(tokens), "deterministic");
    assert!(
        !css.contains("@import") && !css.contains("@theme"),
        "standalone"
    );
    for expected in [
        "  --palette-light: #046dff;\n",
        "  --palette-soft-dark: #152c48;\n",
        "  --accent: var(--palette-light);\n",
        "  --sidebar-active-bg: var(--accent-soft);\n",
        "  --backdrop: #00000066;\n",
        "  --shadow-dialog: 0 20px 70px rgba(0,0,0,.2);\n",
        "  --shadow-popover: 0 8px 28px rgba(0,0,0,.15);\n",
        "  --radius: 8px;\n",
        "  --radius-lg: 16px;\n",
        "  --radius-pill: 9999px;\n",
        "  --radius-sm: 6px;\n",
        "  --radius-xl: 12px;\n",
        "  --radius-xs: 4px;\n",
        "  --font-size-1: 10px;\n",
        "  --font-size-4: 13px;\n",
        "  --font-size-title: 17px;\n",
        "  --font-weight-semibold: 600;\n",
        "  --series-1: #035fd8;\n",
        "  --shadow: 0 1px 2px rgba(15,23,42,.04), 0 1px 3px rgba(15,23,42,.03);\n",
        "  --accent: var(--palette-dark);\n",
        "    --shadow: 0 1px 1px rgba(0,0,0,.24), 0 1px 2px rgba(0,0,0,.18);\n",
    ] {
        assert!(css.contains(expected), "missing {expected:?}");
    }
    for palette in tokens.palettes() {
        let light = tokens.resolve("accent", Mode::Light, palette).unwrap();
        assert!(
            css.contains(&format!("  --palette-swatch-{palette}: {light};\n")),
            "{palette}"
        );
        if palette != tokens.default_palette {
            let dark = tokens.resolve("accent", Mode::Dark, palette).unwrap();
            let soft_light = tokens.resolve("accent-soft", Mode::Light, palette).unwrap();
            let soft_dark = tokens.resolve("accent-soft", Mode::Dark, palette).unwrap();
            let block = format!(
                ":root[data-palette=\"{palette}\"] {{ --palette-light: {light}; --palette-dark: {dark}; \
                     --palette-soft-light: {soft_light}; --palette-soft-dark: {soft_dark}; }}"
            );
            assert!(css.contains(&block), "{palette}");
        }
    }
    assert!(
        !css.contains(":root[data-palette=\"cobalt\"]"),
        "cobalt is the bare :root"
    );
    // A reference that resolves the same way in both modes stays out of the dark blocks.
    let dark = &css[css.find(":root[data-theme=\"dark\"]").unwrap()..];
    assert!(!dark.contains("--sidebar"));
}

#[test]
fn css_helpers_keep_the_hand_written_spelling() {
    assert_eq!(palette_css_var("accent", Mode::Light), "--palette-light");
    assert_eq!(
        palette_css_var("accent-soft", Mode::Dark),
        "--palette-soft-dark"
    );
    assert_eq!(palette_css_var("ring", Mode::Dark), "--palette-ring-dark");
    assert_eq!(radius_css_var("md"), "--radius");
    assert_eq!(radius_css_var("sm"), "--radius-sm");
    assert_eq!(css_number(0.06), ".06");
    assert_eq!(css_number(1.0), "1");
    assert_eq!(css_px(0), "0");
}
