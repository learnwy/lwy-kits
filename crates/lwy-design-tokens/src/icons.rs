//! The semantic icon vocabulary, read from `design/icons.json`.
//!
//! Each icon has a stable kebab-case `id` (the wire form every client exchanges) and the glyph
//! each renderer draws for it: `lucide`, a Lucide component name for the browser, and
//! `sfSymbol`, an SF Symbol name for the Apple apps. A renderer without a glyph for an id does
//! not offer that icon; when it meets an id it does not know, it shows the `fallback` icon.
//!
//! Validation guarantees unique, well-formed ids (each `-`-separated segment starts with a
//! letter, so the PascalCase and camelCase spellings the renderers derive map back to the id),
//! well-formed glyph names, and a fallback the browser can draw.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::sync::LazyLock;

const EMBEDDED: &str = include_str!("../../../design/icons.json");

/// One semantic icon and its glyph per renderer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct IconDef {
    /// Kebab-case wire name (`menu-bar`).
    pub id: String,
    /// Lucide component name (`LayoutDashboard`), when the browser renders this icon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lucide: Option<String>,
    /// SF Symbol name (`square.stack.3d.up`), when the Apple apps render this icon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sf_symbol: Option<String>,
}

/// The whole `icons.json` resource: the vocabulary and its fallback.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Icons {
    /// The resource format version.
    pub version: u32,
    /// The id a renderer shows for an id it does not know.
    pub fallback: String,
    /// The vocabulary, in resource order (renderers keep this order).
    pub icons: Vec<IconDef>,
}

/// Why `icons.json` was rejected.
#[derive(Debug, thiserror::Error)]
pub enum IconsError {
    /// The resource is not valid JSON.
    #[error("icons.json is not valid JSON: {0}")]
    Json(#[from] serde_json::Error),
    /// An id is not kebab-case with letter-led segments.
    #[error("icons.json: `{0}` is not a kebab-case id whose segments start with a letter")]
    InvalidId(String),
    /// An id appears twice.
    #[error("icons.json: id `{0}` is defined twice")]
    DuplicateId(String),
    /// A Lucide mapping is not a component name.
    #[error("icons.json: `{id}`: `{value}` is not a Lucide component name")]
    InvalidLucide {
        /// The icon id.
        id: String,
        /// The mapping as written.
        value: String,
    },
    /// An SF Symbol mapping is not a symbol name.
    #[error("icons.json: `{id}`: `{value}` is not an SF Symbol name")]
    InvalidSfSymbol {
        /// The icon id.
        id: String,
        /// The mapping as written.
        value: String,
    },
    /// The fallback id has no Lucide glyph.
    #[error("icons.json: fallback `{0}` is not an icon with a Lucide glyph")]
    InvalidFallback(String),
}

impl Icons {
    /// Parse and validate an `icons.json` document.
    pub fn parse(json: &str) -> Result<Icons, IconsError> {
        let icons: Icons = serde_json::from_str(json)?;
        icons.validate()?;
        Ok(icons)
    }

    fn validate(&self) -> Result<(), IconsError> {
        let mut seen = BTreeSet::new();
        for icon in &self.icons {
            if !valid_id(&icon.id) {
                return Err(IconsError::InvalidId(icon.id.clone()));
            }
            if !seen.insert(icon.id.as_str()) {
                return Err(IconsError::DuplicateId(icon.id.clone()));
            }
            if let Some(value) = icon.lucide.as_deref().filter(|v| !valid_lucide(v)) {
                return Err(IconsError::InvalidLucide {
                    id: icon.id.clone(),
                    value: value.into(),
                });
            }
            if let Some(value) = icon.sf_symbol.as_deref().filter(|v| !valid_sf_symbol(v)) {
                return Err(IconsError::InvalidSfSymbol {
                    id: icon.id.clone(),
                    value: value.into(),
                });
            }
        }
        let fallback_drawn = self
            .get(&self.fallback)
            .is_some_and(|icon| icon.lucide.is_some());
        if !fallback_drawn {
            return Err(IconsError::InvalidFallback(self.fallback.clone()));
        }
        Ok(())
    }

    /// The icon with `id`.
    pub fn get(&self, id: &str) -> Option<&IconDef> {
        self.icons.iter().find(|icon| icon.id == id)
    }

    /// The icons the browser draws, with their Lucide component names, in resource order.
    pub fn lucide(&self) -> impl Iterator<Item = (&str, &str)> {
        self.icons
            .iter()
            .filter_map(|icon| Some((icon.id.as_str(), icon.lucide.as_deref()?)))
    }

    /// The icons the Apple apps draw, with their SF Symbol names, in resource order.
    pub fn sf_symbols(&self) -> impl Iterator<Item = (&str, &str)> {
        self.icons
            .iter()
            .filter_map(|icon| Some((icon.id.as_str(), icon.sf_symbol.as_deref()?)))
    }
}

/// Kebab-case segments of lowercase letters and digits, each starting with a letter.
fn valid_id(id: &str) -> bool {
    id.split('-').all(|segment| {
        segment.starts_with(|c: char| c.is_ascii_lowercase())
            && segment
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
    })
}

/// A PascalCase identifier (`Grid2X2`).
fn valid_lucide(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_uppercase())
        && name.chars().all(|c| c.is_ascii_alphanumeric())
}

/// Dot-separated lowercase segments (`exclamationmark.triangle.fill`, `battery.100`).
fn valid_sf_symbol(name: &str) -> bool {
    name.split('.').all(|segment| {
        !segment.is_empty()
            && segment
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
    })
}

pub(crate) fn embedded() -> &'static Icons {
    static ICONS: LazyLock<Icons> = LazyLock::new(|| {
        Icons::parse(EMBEDDED).expect("design/icons.json is validated by lwy-design-tokens tests")
    });
    &ICONS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_icons_are_valid_and_keep_the_client_glyphs() {
        let icons = Icons::parse(EMBEDDED).unwrap();
        assert_eq!(icons.fallback, "feature");
        let lucide = |id: &str| icons.get(id).and_then(|i| i.lucide.as_deref());
        let sf = |id: &str| icons.get(id).and_then(|i| i.sf_symbol.as_deref());
        assert_eq!(lucide("atlas"), Some("Map"));
        assert_eq!(lucide("feature"), Some("Grid2X2"));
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
        // The algorithm lab shows `learn` on every client (user decision 2026-10-11): the
        // console's Lucide counterpart of books.vertical.
        assert_eq!(lucide("learn"), Some("Library"));
        // The iPhone's Mac status draws the display-awake state with these (2026-10-16).
        assert_eq!(sf("sun"), Some("sun.max.fill"));
        assert_eq!(sf("moon"), Some("moon"));
        // The time-zone page's "Now" button draws `clock` in the browser too (2026-10-16).
        assert_eq!(lucide("clock"), Some("Clock"));
        // The Packages tools page shows `install` in the apps too (2026-10-16).
        assert_eq!(sf("install"), Some("shippingbox"));
        // An icon no renderer draws is dead vocabulary: every id needs at least one glyph.
        for icon in &icons.icons {
            assert!(
                icon.lucide.is_some() || icon.sf_symbol.is_some(),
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
    fn rejects_malformed_glyph_names_and_unknown_fields() {
        let err = with(|doc| doc["icons"][0]["lucide"] = "lucide-map".into()).unwrap_err();
        assert!(matches!(err, IconsError::InvalidLucide { .. }));
        let err = with(|doc| doc["icons"][1]["sfSymbol"] = "Doc.On".into()).unwrap_err();
        assert!(matches!(err, IconsError::InvalidSfSymbol { .. }));
        let err = with(|doc| doc["icons"][1]["sfSymbol"] = "doc..on".into()).unwrap_err();
        assert!(matches!(err, IconsError::InvalidSfSymbol { .. }));
        let err = with(|doc| doc["icons"][0]["material"] = "map".into()).unwrap_err();
        assert!(matches!(err, IconsError::Json(_)));
    }

    #[test]
    fn rejects_a_fallback_the_browser_cannot_draw() {
        let err = with(|doc| doc["fallback"] = "nope".into()).unwrap_err();
        assert!(matches!(err, IconsError::InvalidFallback(f) if f == "nope"));
        let err = with(|doc| doc["fallback"] = "history".into()).unwrap_err();
        assert!(matches!(err, IconsError::InvalidFallback(f) if f == "history"));
    }
}
