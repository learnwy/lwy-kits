//! Validation of a parsed `tokens.json`: every reference resolves, role references have no
//! cycle, every palette defines the same keys for every mode, and both modes define the same
//! roles and elevations.

use super::{ColorRef, Mode, SemanticMode, Tokens, TokensError};
use std::collections::BTreeSet;

impl Tokens {
    pub(super) fn validate(&self) -> Result<(), TokensError> {
        for (name, value) in &self.primitive.color {
            check_name(name)?;
            if !valid_hex(value) {
                return Err(TokensError::InvalidColor {
                    at: format!("primitive.color.{name}"),
                    value: value.clone(),
                });
            }
        }
        for (name, value) in &self.primitive.radius {
            check_name(name)?;
            check_length(&format!("primitive.radius.{name}"), value)?;
        }
        for (step, value) in &self.primitive.space {
            check_length(&format!("primitive.space.{step}"), value)?;
        }
        for (step, value) in &self.primitive.font_size {
            check_length(&format!("primitive.font-size.{step}"), value)?;
        }
        for (name, value) in &self.primitive.font_size_display {
            check_name(name)?;
            // `--font-size-<name>` shares the numeric scale's prefix, so a name starts with a
            // letter and can never shadow a step.
            if !name.starts_with(|c: char| c.is_ascii_lowercase()) {
                return Err(TokensError::InvalidName(name.clone()));
            }
            check_length(&format!("primitive.font-size-display.{name}"), value)?;
        }
        for (name, &value) in &self.primitive.font_weight {
            check_name(name)?;
            if !(100..=900).contains(&value) || value % 100 != 0 {
                return Err(TokensError::InvalidFontWeight {
                    at: format!("primitive.font-weight.{name}"),
                    value,
                });
            }
        }
        for (name, value) in &self.primitive.illustration {
            check_name(name)?;
            if !valid_hex(value) {
                return Err(TokensError::InvalidColor {
                    at: format!("primitive.illustration.{name}"),
                    value: value.clone(),
                });
            }
        }

        if !self.palette.contains_key(&self.default_palette) {
            return Err(TokensError::UnknownDefaultPalette(
                self.default_palette.clone(),
            ));
        }
        let keys: BTreeSet<&String> = self.palette.values().flat_map(|p| p.keys()).collect();
        for (palette, values) in &self.palette {
            check_name(palette)?;
            for key in &keys {
                check_name(key)?;
                let Some(modes) = values.get(*key) else {
                    return Err(TokensError::MissingPaletteKey {
                        palette: palette.clone(),
                        key: (*key).clone(),
                    });
                };
                for mode in Mode::ALL {
                    let Some(value) = modes.get(&mode) else {
                        return Err(TokensError::MissingPaletteMode {
                            palette: palette.clone(),
                            key: (*key).clone(),
                            mode: mode.as_str(),
                        });
                    };
                    let at = format!("palette.{palette}.{key}.{}", mode.as_str());
                    self.check_literal(&at, value)?;
                }
            }
        }

        let modes: Vec<(Mode, &SemanticMode)> = Mode::ALL
            .iter()
            .map(|&mode| {
                self.semantic
                    .get(&mode)
                    .map(|s| (mode, s))
                    .ok_or(TokensError::MissingMode(mode.as_str()))
            })
            .collect::<Result<_, _>>()?;
        let roles: BTreeSet<&String> = modes.iter().flat_map(|(_, s)| s.colors.keys()).collect();
        for &(mode, semantic) in &modes {
            for role in &roles {
                check_name(role)?;
                if !semantic.colors.contains_key(*role) {
                    return Err(TokensError::MissingRole {
                        role: (*role).clone(),
                        mode: mode.as_str(),
                    });
                }
            }
            for (role, value) in &semantic.colors {
                let at = format!("semantic.{}.{role}", mode.as_str());
                match ColorRef::parse(value) {
                    None => {
                        return Err(TokensError::InvalidColor {
                            at,
                            value: value.clone(),
                        });
                    }
                    Some(ColorRef::Hex(_)) => {}
                    Some(ColorRef::Primitive(name)) => self.check_primitive(&at, name)?,
                    Some(ColorRef::Role(name)) => {
                        if !semantic.colors.contains_key(name) {
                            return Err(TokensError::UnknownRole {
                                at,
                                name: name.into(),
                            });
                        }
                    }
                    Some(ColorRef::Palette(key)) => {
                        if !keys.iter().any(|k| k.as_str() == key) {
                            return Err(TokensError::UnknownPaletteKey {
                                at,
                                key: key.into(),
                            });
                        }
                    }
                }
            }
            for role in semantic.colors.keys() {
                let mut seen = BTreeSet::new();
                let mut current = role.as_str();
                while let Some(ColorRef::Role(next)) = ColorRef::parse(&semantic.colors[current]) {
                    if !seen.insert(current) {
                        return Err(TokensError::Cycle {
                            mode: mode.as_str(),
                            role: role.clone(),
                        });
                    }
                    current = next;
                }
            }
            let shadows = std::iter::once(("shadow".to_string(), &semantic.shadow)).chain(
                semantic
                    .elevation
                    .iter()
                    .map(|(name, layers)| (format!("elevation.{name}"), layers)),
            );
            for (field, layers) in shadows {
                for (i, layer) in layers.iter().enumerate() {
                    let at = format!("semantic.{}.{field}[{i}]", mode.as_str());
                    self.check_literal(&at, &layer.color)?;
                    if !(0.0..=1.0).contains(&layer.opacity) {
                        return Err(TokensError::InvalidOpacity {
                            at,
                            value: layer.opacity,
                        });
                    }
                }
            }
        }
        // Every mode defines the same elevations, with kebab-case names.
        let names: BTreeSet<&String> = modes
            .iter()
            .flat_map(|(_, semantic)| semantic.elevation.keys())
            .collect();
        for &(mode, semantic) in &modes {
            for name in &names {
                check_name(name)?;
                if !semantic.elevation.contains_key(*name) {
                    return Err(TokensError::MissingRole {
                        role: format!("elevation.{name}"),
                        mode: mode.as_str(),
                    });
                }
            }
        }
        Ok(())
    }

    /// A value that must not depend on a mode or palette: a hex or a primitive.
    fn check_literal(&self, at: &str, value: &str) -> Result<(), TokensError> {
        match ColorRef::parse(value) {
            Some(ColorRef::Hex(_)) => Ok(()),
            Some(ColorRef::Primitive(name)) => self.check_primitive(at, name),
            Some(ColorRef::Role(_) | ColorRef::Palette(_)) => {
                Err(TokensError::ReferenceNotAllowed {
                    at: at.into(),
                    value: value.into(),
                })
            }
            None => Err(TokensError::InvalidColor {
                at: at.into(),
                value: value.into(),
            }),
        }
    }

    fn check_primitive(&self, at: &str, name: &str) -> Result<(), TokensError> {
        if self.primitive.color.contains_key(name) {
            Ok(())
        } else {
            Err(TokensError::UnknownPrimitive {
                at: at.into(),
                name: name.into(),
            })
        }
    }
}

/// `#rrggbb` or `#rrggbbaa`, lowercase or uppercase hex digits.
pub(super) fn valid_hex(value: &str) -> bool {
    value.strip_prefix('#').is_some_and(|digits| {
        matches!(digits.len(), 6 | 8) && digits.chars().all(|c| c.is_ascii_hexdigit())
    })
}

fn check_name(name: &str) -> Result<(), TokensError> {
    let valid = !name.is_empty()
        && !name.starts_with('-')
        && !name.ends_with('-')
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if valid {
        Ok(())
    } else {
        Err(TokensError::InvalidName(name.into()))
    }
}

fn check_length(at: &str, value: &str) -> Result<(), TokensError> {
    let valid = value
        .strip_suffix("px")
        .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
    if valid {
        Ok(())
    } else {
        Err(TokensError::InvalidLength {
            at: at.into(),
            value: value.into(),
        })
    }
}
