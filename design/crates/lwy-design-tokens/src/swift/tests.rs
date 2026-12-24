use super::*;

#[test]
fn tokens_swift_resolves_every_role_per_palette_and_scheme() {
    let tokens = crate::tokens();
    let swift = render_tokens_swift(tokens);
    assert_eq!(swift, render_tokens_swift(tokens), "deterministic");
    for role in tokens.roles() {
        assert!(swift.contains(&format!(".{}", case_name(role))), "{role}");
    }
    assert!(swift.contains("case sidebarActiveBg = \"sidebar-active-bg\""));
    assert!(swift.contains("case .bg: return dark ? 0x0b0e14ff : 0xf7f8faff\n"));
    for (role, case) in [("accent", "accent"), ("accent-soft", "accentSoft")] {
        let (_, cases) = swift
            .split_once(&format!("case .{case}:\n            switch palette {{\n"))
            .unwrap();
        let (cases, _) = cases.split_once('}').unwrap();
        for palette in tokens.palettes() {
            let dark = swift_rgba(tokens.resolve(role, Mode::Dark, palette).unwrap());
            let light = swift_rgba(tokens.resolve(role, Mode::Light, palette).unwrap());
            assert!(
                cases.contains(&format!(
                    "case .{palette}: return dark ? {dark} : {light}\n"
                )),
                "{role}/{palette}"
            );
        }
    }
    assert!(swift.contains("public static let md: CGFloat = 8\n"));
    assert!(swift.contains("public static let lg: CGFloat = 16\n"));
    assert!(
        swift.contains("public enum FontSize {\n        public static let step1: CGFloat = 10\n")
    );
    assert!(swift.contains("public static let step8: CGFloat = 32\n"));
}

#[test]
fn swift_helpers_spell_cases_and_literals() {
    assert_eq!(case_name("web-embed"), "webEmbed");
    assert_eq!(case_name("manage"), "manage");
    assert_eq!(case_decl("bg"), "    case bg\n");
    assert_eq!(case_decl("fg-muted"), "    case fgMuted = \"fg-muted\"\n");
    assert_eq!(swift_rgba("#1677ff"), "0x1677ffff");
    assert_eq!(swift_rgba("#10202e80"), "0x10202e80");
}
