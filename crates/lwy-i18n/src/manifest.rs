//! `i18n.toml`: which catalogs a repository has, which files are generated from them, which
//! sources the unused-key check reads, and which exceptions the audit allows. Every path and glob
//! is relative to the manifest's directory.
//!
//! ```toml
//! [audit]                        # optional; the audit's scope while a repository migrates
//! include = ["packages/console/src/features/utilities/**"]
//!
//! [[web]]                        # catalogs → sibling `<name>.strings.ts` dictionaries
//! catalogs = ["packages/console/src/**/*.strings.json"]
//! runtime = "@lwy/presentation"  # where `TranslationDictionary` is imported from
//! sources = ["packages/console/src/**/*.ts", "packages/console/src/**/*.tsx"]
//!
//! [[web.single]]                 # one catalog → one keyed module
//! catalog = "design/strings.json"
//! output = "web/packages/console/src/shell-strings/shell-strings.ts"
//! prefix = "shell"
//! summary = "Shell wording shared with the daemon and the Apple apps"
//! command = "lwy handbook shell-strings --apply"
//! order = ["group"]
//!
//! [[apple]]
//! catalogs = ["clients/apple/i18n/*.strings.json"]
//! shared = ["design/strings.json"] # keys reach this catalog only through `aliases`
//! xcstrings = "clients/apple/Sources/LwyStrings/Resources/Localizable.xcstrings"
//! swift = "clients/apple/Sources/LwyStrings/LwyStringKeys.swift"
//! titles = true
//! contracts = ["../../libs/apple/LwyKit/i18n/keys.json"]
//! aliases = { "menuBarManager.title" = "feature.menu-bar-manager" }
//!
//! [[apple.infoplist]]            # one per app target
//! catalogs = ["clients/apple/i18n/info-plist-mac.strings.json"]
//! output = "clients/apple/Apps/LwyMac/InfoPlist.xcstrings"
//!
//! [[titles]]                     # titles owned by keyed TOML files
//! sources = ["packages/*/package.toml"]
//!
//! [[kit]]                        # a kit's key contract → its Swift key enum
//! contract = "LwyKit/i18n/keys.json"
//! swift = "LwyKit/Sources/LwyI18n/LwyKitStringKey.swift"
//! swift_type = "LwyKitStringKey"
//! sources = ["LwyKit/Sources/**/*.swift"]
//!
//! [[allow]]
//! paths = ["docs/learn/**"]
//! class = "content"
//! reason = "Long-form learning material is Markdown content, not UI text."
//! ```

use serde::Deserialize;
use std::collections::BTreeMap;

/// The parsed manifest.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    /// The audit's scope.
    #[serde(default)]
    pub audit: Audit,
    /// Web catalog groups.
    #[serde(default)]
    pub web: Vec<Web>,
    /// Apple outputs.
    #[serde(default)]
    pub apple: Vec<Apple>,
    /// Title sources.
    #[serde(default)]
    pub titles: Vec<Titles>,
    /// Kit key contracts rendered as Swift key enums.
    #[serde(default)]
    pub kit: Vec<Kit>,
    /// Audit exceptions.
    #[serde(default)]
    pub allow: Vec<Allow>,
}

/// The audit's scope.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Audit {
    /// Globs of the files the audit reads; the whole repository by default.
    #[serde(default = "everything")]
    pub include: Vec<String>,
}

impl Default for Audit {
    fn default() -> Self {
        Audit {
            include: everything(),
        }
    }
}

fn everything() -> Vec<String> {
    vec!["**".to_owned()]
}

/// A group of web catalogs, each generating a sibling `<name>.strings.ts`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Web {
    /// Globs of `*.strings.json` catalogs.
    #[serde(default)]
    pub catalogs: Vec<String>,
    /// Module the generated dictionaries import `TranslationDictionary` from.
    #[serde(default = "default_runtime")]
    pub runtime: String,
    /// Whether each module also exports `<export>ById` (catalog id → source text).
    #[serde(default)]
    pub ids: bool,
    /// Globs of the sources whose literals the unused-key check reads; no check when empty.
    #[serde(default)]
    pub sources: Vec<String>,
    /// Keyed single modules.
    #[serde(default)]
    pub single: Vec<Single>,
}

fn default_runtime() -> String {
    "@lwy/presentation".to_owned()
}

/// One catalog rendered as one keyed module (`<prefix>Strings`, `<prefix>Text`, ...).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Single {
    /// The catalog.
    pub catalog: String,
    /// The generated module.
    pub output: String,
    /// Identifier prefix of every export (`shell` → `ShellLang`, `shellStrings`).
    pub prefix: String,
    /// What the wording is, for the module's doc comment.
    pub summary: String,
    /// The command the header names as the generator.
    #[serde(default = "default_command")]
    pub command: String,
    /// Key prefixes whose ids are exported in catalog order (`group` → `<prefix>GroupOrder`).
    #[serde(default)]
    pub order: Vec<String>,
    /// Whether the `[[titles]]` keys join the module.
    #[serde(default)]
    pub titles: bool,
}

fn default_command() -> String {
    "make i18n".to_owned()
}

/// One Apple string catalog with its optional Swift accessors.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Apple {
    /// Globs of the catalogs it carries.
    #[serde(default)]
    pub catalogs: Vec<String>,
    /// Globs of catalogs shared with other outputs (a web shell module): their keys join this
    /// catalog only as the targets of `aliases`, so a key no Apple source shows is not published.
    #[serde(default)]
    pub shared: Vec<String>,
    /// The generated `Localizable.xcstrings`.
    pub xcstrings: String,
    /// The generated Swift accessors; the file name ends in `StringKeys.swift`.
    #[serde(default)]
    pub swift: Option<String>,
    /// The accessor namespace (`<swift_type>`) and key enum (`<swift_type>Key`).
    #[serde(default = "default_swift_type")]
    pub swift_type: String,
    /// The module that defines `L` and `AppLanguage`.
    #[serde(default = "default_swift_import")]
    pub swift_import: String,
    /// Whether the `[[titles]]` keys join the catalog.
    #[serde(default)]
    pub titles: bool,
    /// Additional Apple key → existing key whose texts it repeats.
    #[serde(default)]
    pub aliases: BTreeMap<String, String>,
    /// Kit key contracts (`{"keys": [...]}`) every key of which this catalog must define.
    #[serde(default)]
    pub contracts: Vec<String>,
    /// Globs of the Swift sources the unused-key check reads; no check when empty.
    #[serde(default)]
    pub sources: Vec<String>,
    /// The generated `InfoPlist.xcstrings` files (one per app target) and their catalogs.
    #[serde(default)]
    pub infoplist: Vec<InfoPlist>,
}

/// A kit's key contract (`{"keys": [...]}`: the keys the kit looks up, which each product's
/// catalog defines) and the Swift key enum generated from it.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Kit {
    /// The contract file.
    pub contract: String,
    /// The generated Swift enum; the file name ends in `StringKey.swift`.
    pub swift: String,
    /// The enum's name.
    pub swift_type: String,
    /// Globs of the kit's Swift sources; every contract key must be named by one (`.<member>`).
    #[serde(default)]
    pub sources: Vec<String>,
}

fn default_swift_type() -> String {
    "LwyStrings".to_owned()
}

fn default_swift_import() -> String {
    "LwyI18n".to_owned()
}

/// The Info.plist string catalog.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct InfoPlist {
    /// Globs of the catalogs; an entry's `apple` names its Info.plist key.
    pub catalogs: Vec<String>,
    /// The generated `InfoPlist.xcstrings`.
    pub output: String,
}

/// Titles owned by keyed TOML files (`[[features]]` in `package.toml`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Titles {
    /// Globs of the TOML files.
    pub sources: Vec<String>,
    /// The array of tables that holds the items.
    #[serde(default = "default_table")]
    pub table: String,
    /// The field holding an item's id.
    #[serde(default = "default_id")]
    pub id: String,
    /// The field holding the `{ <lang> = text }` table.
    #[serde(default = "default_text")]
    pub text: String,
    /// The catalog key; `{id}` is replaced by the item's id.
    #[serde(default = "default_key")]
    pub key: String,
    /// The source language.
    #[serde(default = "default_source")]
    pub source: String,
    /// Every language a title carries.
    #[serde(default = "default_languages")]
    pub languages: Vec<String>,
}

fn default_table() -> String {
    "features".to_owned()
}
fn default_id() -> String {
    "id".to_owned()
}
fn default_text() -> String {
    "title".to_owned()
}
fn default_key() -> String {
    "feature.{id}".to_owned()
}
fn default_source() -> String {
    "en".to_owned()
}
fn default_languages() -> Vec<String> {
    vec!["en".to_owned(), "zh-Hans".to_owned()]
}

/// Why an audit exception exists.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AllowClass {
    /// Long-form content that is not UI text (learning material, prose in the content's language).
    Content,
    /// Test or sample data whose bytes are the subject of a test.
    Fixture,
    /// Output of another generator that owns its bytes.
    Generated,
    /// Third-party material kept as received.
    Vendor,
    /// Existing violations recorded on adoption; the list only shrinks.
    Baseline,
}

/// An audit exception. Each must still match a file, so a stale exception fails the check.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Allow {
    /// Globs of the excepted files.
    pub paths: Vec<String>,
    /// Why.
    pub class: AllowClass,
    /// The specific reason, for a reviewer.
    pub reason: String,
}

impl Manifest {
    /// Parse `i18n.toml`.
    pub fn parse(text: &str) -> Result<Manifest, toml::de::Error> {
        toml::from_str(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_documented_example_parses() {
        let doc = include_str!("manifest.rs")
            .lines()
            .skip_while(|l| !l.starts_with("//! ```toml"))
            .skip(1)
            .take_while(|l| !l.starts_with("//! ```"))
            .map(|l| l.strip_prefix("//! ").unwrap_or(""))
            .collect::<Vec<_>>()
            .join("\n");
        let m = Manifest::parse(&doc).unwrap();
        assert_eq!(m.web.len(), 1);
        assert_eq!(m.web[0].runtime, "@lwy/presentation");
        assert_eq!(m.web[0].single[0].prefix, "shell");
        assert_eq!(m.web[0].single[0].order, ["group"]);
        assert_eq!(m.apple[0].swift_type, "LwyStrings");
        assert_eq!(
            m.apple[0].aliases["menuBarManager.title"],
            "feature.menu-bar-manager"
        );
        assert_eq!(m.apple[0].shared, ["design/strings.json"]);
        assert_eq!(m.apple[0].infoplist.len(), 1);
        assert_eq!(m.kit[0].swift_type, "LwyKitStringKey");
        assert_eq!(m.titles[0].key, "feature.{id}");
        assert_eq!(m.allow[0].class, AllowClass::Content);
        assert_eq!(m.audit.include.len(), 1);
    }

    #[test]
    fn defaults_and_rejections() {
        let m = Manifest::parse("").unwrap();
        assert_eq!(m.audit.include, ["**"]);
        assert!(m.web.is_empty() && m.apple.is_empty());
        assert!(Manifest::parse("[[web]]\ncatalog = []\n").is_err());
        let bad_class = "[[allow]]\npaths = [\"a\"]\nclass = \"misc\"\nreason = \"x\"\n";
        assert!(Manifest::parse(bad_class).is_err());
        let single = "[[web]]\n[[web.single]]\ncatalog = \"a.json\"\noutput = \"a.ts\"\nprefix = \"a\"\nsummary = \"A\"\n";
        let m = Manifest::parse(single).unwrap();
        assert_eq!(m.web[0].single[0].command, "make i18n");
    }
}
