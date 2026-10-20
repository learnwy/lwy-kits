//! The semantic icon vocabulary, read from `design/icons.json`.
//!
//! Each icon has a stable kebab-case `id` (the wire form every client exchanges) and the glyph
//! each renderer draws for it: `glyph`, the name of one of our own drawings in the `glyphs` table
//! for the browser, and `sfSymbol`, an SF Symbol name for the Apple apps. A renderer without a
//! glyph for an id does not offer that icon; when it meets an id it does not know, it shows the
//! `fallback` icon.
//!
//! A drawing is a list of SVG path data strings in a 24×24 box, stroked with `currentColor` at
//! width 2 with round caps and joins, and never filled.
//!
//! Validation guarantees unique, well-formed ids (each `-`-separated segment starts with a
//! letter, so the PascalCase and camelCase spellings the renderers derive map back to the id),
//! well-formed glyph and symbol names, drawings that are path data only and are each used, and a
//! fallback the browser can draw.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

const EMBEDDED: &str = include_str!("../../../design/icons.json");

/// One semantic icon and its glyph per renderer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct IconDef {
    /// Kebab-case wire name (`menu-bar`).
    pub id: String,
    /// The drawing in [`Icons::glyphs`] (`calendar-clock`), when the browser renders this icon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub glyph: Option<String>,
    /// SF Symbol name (`square.stack.3d.up`), when the Apple apps render this icon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sf_symbol: Option<String>,
}

/// The whole `icons.json` resource: the vocabulary, its fallback, and the drawings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Icons {
    /// The resource format version.
    pub version: u32,
    /// The id a renderer shows for an id it does not know.
    pub fallback: String,
    /// The vocabulary, in resource order (renderers keep this order).
    pub icons: Vec<IconDef>,
    /// Kebab-case drawing name → its SVG path data, in a 24×24 box.
    pub glyphs: BTreeMap<String, Vec<String>>,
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
    /// An icon names a drawing the `glyphs` table does not have.
    #[error("icons.json: `{id}`: no glyph named `{glyph}`")]
    UnknownGlyph {
        /// The icon id.
        id: String,
        /// The glyph as written.
        glyph: String,
    },
    /// An SF Symbol mapping is not a symbol name.
    #[error("icons.json: `{id}`: `{value}` is not an SF Symbol name")]
    InvalidSfSymbol {
        /// The icon id.
        id: String,
        /// The mapping as written.
        value: String,
    },
    /// A drawing's name is not kebab-case, it has no paths, or a path is not SVG path data.
    #[error("icons.json: glyph `{0}` is not a kebab-case name with SVG path data")]
    InvalidGlyph(String),
    /// No icon uses a drawing.
    #[error("icons.json: glyph `{0}` is not used by any icon")]
    UnusedGlyph(String),
    /// The fallback id has no browser glyph.
    #[error("icons.json: fallback `{0}` is not an icon with a glyph")]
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
            if let Some(glyph) = icon.glyph.as_deref() {
                if !self.glyphs.contains_key(glyph) {
                    return Err(IconsError::UnknownGlyph {
                        id: icon.id.clone(),
                        glyph: glyph.into(),
                    });
                }
            }
            if let Some(value) = icon.sf_symbol.as_deref().filter(|v| !valid_sf_symbol(v)) {
                return Err(IconsError::InvalidSfSymbol {
                    id: icon.id.clone(),
                    value: value.into(),
                });
            }
        }
        let used: BTreeSet<&str> = self.browser().map(|(_, glyph)| glyph).collect();
        for (name, paths) in &self.glyphs {
            if !valid_id(name) || paths.is_empty() || !paths.iter().all(|d| valid_path(d)) {
                return Err(IconsError::InvalidGlyph(name.clone()));
            }
            if !used.contains(name.as_str()) {
                return Err(IconsError::UnusedGlyph(name.clone()));
            }
        }
        let fallback_drawn = self
            .get(&self.fallback)
            .is_some_and(|icon| icon.glyph.is_some());
        if !fallback_drawn {
            return Err(IconsError::InvalidFallback(self.fallback.clone()));
        }
        Ok(())
    }

    /// The icon with `id`.
    pub fn get(&self, id: &str) -> Option<&IconDef> {
        self.icons.iter().find(|icon| icon.id == id)
    }

    /// The icons the browser draws, with their glyph names, in resource order.
    pub fn browser(&self) -> impl Iterator<Item = (&str, &str)> {
        self.icons
            .iter()
            .filter_map(|icon| Some((icon.id.as_str(), icon.glyph.as_deref()?)))
    }

    /// The path data of the drawing named `glyph`.
    pub fn paths(&self, glyph: &str) -> &[String] {
        self.glyphs.get(glyph).map_or(&[], Vec::as_slice)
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

/// SVG path data: a move-to, then only path commands, numbers, and separators. The renderers
/// write it into string literals and `d` attributes, so nothing else may appear.
fn valid_path(d: &str) -> bool {
    d.starts_with(['M', 'm'])
        && d.chars()
            .all(|c| "MmLlHhVvCcSsQqTtAaZz0123456789.,- ".contains(c))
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
mod tests;
