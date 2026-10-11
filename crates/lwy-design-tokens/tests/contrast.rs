//! WCAG 2.x contrast for the text-on-surface pairs every client draws, in both modes and every
//! palette: body text on the canvas, text on an accent fill, and each status color on its soft
//! background. AA for normal text needs a ratio of at least 4.5:1. A new failing pair fails the
//! build; changing a token to fix one is a visible change that needs its own decision.
//!
//! Baseline: the pairs below AA when the test was added (2026-10-11) are listed in
//! `KNOWN_BELOW_AA` and await that decision. The list must match exactly: a new failure fails,
//! and a fixed pair fails until its entry is removed, so the list only shrinks.

use lwy_design_tokens::{Mode, tokens};

/// Foreground role on background role.
const PAIRS: [(&str, &str); 6] = [
    ("fg", "bg"),
    ("accent-fg", "accent"),
    ("ok", "ok-soft"),
    ("warn", "warn-soft"),
    ("crit", "crit-soft"),
    ("info", "info-soft"),
];

const AA_NORMAL_TEXT: f64 = 4.5;

/// `palette/mode: fg on bg` pairs below AA on 2026-10-11 (ratios in the comments). Remove an
/// entry when its tokens change; never add one.
const KNOWN_BELOW_AA: [&str; 13] = [
    "cobalt/light: accent-fg on accent", // #ffffff on #1677ff = 4.10:1
    "cobalt/light: ok on ok-soft",       // #0f9d58 on #e6f4ec = 3.09:1
    "cobalt/light: warn on warn-soft",   // #9a6510 on #fbf1dc = 4.41:1
    "cobalt/light: crit on crit-soft",   // #d64545 on #fbe9e9 = 3.74:1
    "plum/light: ok on ok-soft",
    "plum/light: warn on warn-soft",
    "plum/light: crit on crit-soft",
    "slate/light: ok on ok-soft",
    "slate/light: warn on warn-soft",
    "slate/light: crit on crit-soft",
    "tide/light: ok on ok-soft",
    "tide/light: warn on warn-soft",
    "tide/light: crit on crit-soft",
];

fn channel(c: u8) -> f64 {
    let c = f64::from(c) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Relative luminance of an opaque `#rrggbb` (an alpha suffix must be `ff`).
fn luminance(hex: &str) -> f64 {
    let digits = hex.trim_start_matches('#');
    assert!(
        digits.len() == 6 || digits.ends_with("ff"),
        "{hex}: contrast is defined for opaque colors"
    );
    let byte = |i: usize| u8::from_str_radix(&digits[i..i + 2], 16).expect("hex digits");
    0.2126 * channel(byte(0)) + 0.7152 * channel(byte(2)) + 0.0722 * channel(byte(4))
}

fn ratio(a: &str, b: &str) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

#[test]
fn luminance_and_ratio_match_the_wcag_reference_values() {
    assert!((ratio("#000000", "#ffffff") - 21.0).abs() < 1e-9);
    assert!((ratio("#ffffff", "#ffffff") - 1.0).abs() < 1e-9);
    // #767676 on white is the classic 4.54:1 boundary gray.
    assert!((ratio("#767676", "#ffffff") - 4.54).abs() < 0.01);
}

#[test]
fn text_pairs_meet_wcag_aa_in_both_modes_and_every_palette_except_the_baseline() {
    let tokens = tokens();
    let mut failures = Vec::new();
    let mut below = Vec::new();
    for palette in tokens.palettes() {
        for mode in Mode::ALL {
            for (fg, bg) in PAIRS {
                let resolve = |role| {
                    tokens
                        .resolve(role, mode, palette)
                        .unwrap_or_else(|| panic!("{role} resolves in {palette}/{}", mode.as_str()))
                };
                let (fg_hex, bg_hex) = (resolve(fg), resolve(bg));
                let r = ratio(fg_hex, bg_hex);
                if r < AA_NORMAL_TEXT {
                    let key = format!("{palette}/{}: {fg} on {bg}", mode.as_str());
                    if !KNOWN_BELOW_AA.contains(&key.as_str()) {
                        failures.push(format!("{key}: {fg_hex} on {bg_hex} = {r:.2}:1"));
                    }
                    below.push(key);
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "pairs below WCAG AA (4.5:1) outside the baseline:\n{}",
        failures.join("\n")
    );
    let fixed: Vec<_> = KNOWN_BELOW_AA
        .iter()
        .filter(|known| !below.iter().any(|key| key == *known))
        .collect();
    assert!(
        fixed.is_empty(),
        "baseline entries that now meet AA; remove them from KNOWN_BELOW_AA: {fixed:?}"
    );
}
