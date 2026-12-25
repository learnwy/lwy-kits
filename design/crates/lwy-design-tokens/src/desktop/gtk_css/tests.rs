use super::*;

#[test]
fn gtk_css_renders_define_colors_and_all_palettes_in_both_modes() {
    let css = render_tokens_gtk_css(crate::tokens());
    assert!(css.contains("@define-color lwy_bg #"));
    assert!(css.contains("window.lwy-mode-light.lwy-palette-cobalt"));
    assert!(css.contains("window.lwy-mode-dark.lwy-palette-emerald"));
    assert!(css.contains(".lwy-accent-pill"));
}

#[test]
fn rust_tokens_renders_all_palettes_and_role_resolver() {
    let rs = render_tokens_rust(crate::tokens());
    assert!(rs.contains("pub const DEFAULT_PALETTE: &str = \"cobalt\";"));
    assert!(rs.contains("pub enum TokenRole"));
    assert!(rs.contains("TokenRole::Accent"));
    assert!(rs.contains("pub fn resolve_color_hex"));
}
