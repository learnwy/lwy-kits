//! A bundle: the contract types one generated file carries, collected from their Rust
//! definitions through `schemars`, plus named constants and serialized fixtures.

use crate::model::{Constant, Decl};
use crate::parse::{ParseError, declarations};
use schemars::JsonSchema;
use schemars::generate::{SchemaGenerator, SchemaSettings};
use serde::Serialize;
use serde_json::Value;

/// Contract types, constants, and fixtures for one pair of generated files.
///
/// Schemas are taken in the *serialize* contract: a field the Rust serializer may omit is
/// optional, a defaulted field is still present, so a client decodes exactly what the owner
/// writes.
pub struct Bundle {
    generator: SchemaGenerator,
    constants: Vec<Constant>,
    fixtures: Vec<(String, Value)>,
}

impl Default for Bundle {
    fn default() -> Self {
        Self::new()
    }
}

impl Bundle {
    /// An empty bundle.
    pub fn new() -> Self {
        Self {
            generator: SchemaSettings::draft2020_12()
                .for_serialize()
                .into_generator(),
            constants: Vec::new(),
            fixtures: Vec::new(),
        }
    }

    /// Add `T` and every named type it reaches.
    #[must_use]
    pub fn add<T: JsonSchema>(mut self) -> Self {
        self.generator.subschema_for::<T>();
        self
    }

    /// Add a named string constant.
    #[must_use]
    pub fn constant(mut self, ts_name: &str, swift_name: &str, value: &str, doc: &str) -> Self {
        self.constants.push(Constant {
            ts_name: ts_name.to_owned(),
            swift_name: swift_name.to_owned(),
            value: value.to_owned(),
            doc: doc.to_owned(),
        });
        self
    }

    /// Add a fixture: `value` as the owner serializes it, for the consumers' decode tests.
    ///
    /// # Panics
    /// When `value` does not serialize, which a contract type never does.
    #[must_use]
    pub fn fixture<T: Serialize>(mut self, name: &str, value: &T) -> Self {
        let value = serde_json::to_value(value).expect("a contract value serializes");
        self.fixtures.push((name.to_owned(), value));
        self
    }

    /// The declarations, ordered by type name.
    pub fn declarations(&self) -> Result<Vec<Decl>, ParseError> {
        declarations(self.generator.definitions())
    }

    /// The constants, in the order added.
    pub fn constants(&self) -> &[Constant] {
        &self.constants
    }

    /// The fixtures as one pretty JSON object keyed by fixture name, in the order added, with
    /// a trailing newline. JSON has no comments, so `note` (who generated the file, that it
    /// must not be edited) is the first member, `_generated`.
    pub fn fixtures_json(&self, note: &str) -> String {
        let mut out = format!(
            "{{\n  \"_generated\": {}{}\n",
            serde_json::to_string(note).expect("a string serializes"),
            if self.fixtures.is_empty() { "" } else { "," }
        );
        for (index, (name, value)) in self.fixtures.iter().enumerate() {
            let body = serde_json::to_string_pretty(value).expect("a JSON value serializes");
            let body = body.replace('\n', "\n  ");
            let comma = if index + 1 < self.fixtures.len() {
                ","
            } else {
                ""
            };
            out.push_str(&format!(
                "  {}: {body}{comma}\n",
                serde_json::to_string(name).expect("a string serializes")
            ));
        }
        out.push_str("}\n");
        out
    }
}
