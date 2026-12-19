//! What can be wrong with a catalog. Validation reports every problem it finds, not the first.

use crate::core::text::PlaceholderError;
use std::fmt;
use thiserror::Error;

/// One catalog problem.
#[derive(Debug, Error)]
pub enum CatalogError {
    /// The file is not JSON of the catalog shape.
    #[error("not a catalog: {0}")]
    Json(#[from] serde_json::Error),
    /// `version` is neither 1 nor 2.
    #[error("unsupported version {0}; a catalog is version 1 or 2")]
    Version(u32),
    /// `source` is not one of `languages`.
    #[error("source language `{0}` is not in `languages`")]
    SourceNotListed(String),
    /// A language is listed twice.
    #[error("language `{0}` is listed twice")]
    DuplicateLanguage(String),
    /// A key does not follow the key format.
    #[error("key `{0}` does not match ^[a-z][A-Za-z0-9]*([./-][A-Za-z0-9]+)*$")]
    BadKey(String),
    /// `namespace` does not follow the key format.
    #[error("namespace `{0}` does not match the key format")]
    BadNamespace(String),
    /// `export` is not a TypeScript identifier.
    #[error("export `{0}` is not an identifier")]
    BadExport(String),
    /// A key lacks a listed language.
    #[error("key `{key}` has no `{lang}` text; every key carries every language")]
    MissingText {
        /// The key.
        key: String,
        /// The missing language.
        lang: String,
    },
    /// A key has a text in a language the catalog does not list.
    #[error("key `{key}` has `{lang}`, which is neither a listed language nor a known field")]
    UnlistedLanguage {
        /// The key.
        key: String,
        /// The unlisted language or unknown field.
        lang: String,
    },
    /// A text is empty or only whitespace.
    #[error("key `{key}` has an empty `{lang}` text")]
    EmptyText {
        /// The key.
        key: String,
        /// The language.
        lang: String,
    },
    /// A text breaks the placeholder grammar.
    #[error("key `{key}` `{lang}`: {error}")]
    Placeholder {
        /// The key.
        key: String,
        /// The language.
        lang: String,
        /// What is wrong.
        error: PlaceholderError,
    },
    /// A translation's placeholders differ from the source text's.
    #[error("key `{key}`: `{lang}` uses {{{found}}} but the source text uses {{{expected}}}")]
    PlaceholderParity {
        /// The key.
        key: String,
        /// The translation's language.
        lang: String,
        /// The source text's placeholder names, comma-separated.
        expected: String,
        /// The translation's placeholder names, comma-separated.
        found: String,
    },
    /// `params` declares names other than the placeholders the text uses.
    #[error("key `{key}`: `params` declares {{{declared}}} but the text uses {{{used}}}")]
    ParamDeclaration {
        /// The key.
        key: String,
        /// Declared names, comma-separated.
        declared: String,
        /// Used names, comma-separated.
        used: String,
    },
    /// A parameter type is not `string`, `int`, or `number`.
    #[error("key `{key}`: parameter `{name}` has type `{kind}`; use string, int, or number")]
    ParamKind {
        /// The key.
        key: String,
        /// The parameter.
        name: String,
        /// The unknown type.
        kind: String,
    },
    /// A plural block's selector is declared as something other than `int`.
    #[error("key `{key}`: `{name}` selects a plural form, so its type is `int`")]
    PluralKind {
        /// The key.
        key: String,
        /// The selector.
        name: String,
    },
    /// A metadata field has the wrong JSON type.
    #[error("key `{key}`: `{field}` must be {expected}")]
    BadField {
        /// The key.
        key: String,
        /// The field.
        field: &'static str,
        /// The JSON type it must have.
        expected: &'static str,
    },
}

/// Every problem found in one catalog.
#[derive(Debug, Default)]
pub struct CatalogErrors(pub Vec<CatalogError>);

impl fmt::Display for CatalogErrors {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let lines: Vec<String> = self.0.iter().map(ToString::to_string).collect();
        f.write_str(&lines.join("\n"))
    }
}

impl std::error::Error for CatalogErrors {}
