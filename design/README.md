# lwy-design

Design tokens, the semantic icon vocabulary, and their generators for the lwy clients.
Every client renders the same roles, spacing, radii, colors, and icon identities from the
resources here; each keeps its own glyphs (our own SVG drawings in the browser, SF Symbols on
Apple) mapped from the same semantic name. This repository depends on nothing but
`lwy-standards` (formatting and lint settings).

It is consumed by path: the composition root mounts it at `libs/design`, next to the products
(`lwy/code`, `self/code`, `work/code`) and `libs/standards`.

| Path | Contents |
| --- | --- |
| `design/tokens.json` | Primitive colors, radius (`sm` 6, `md` 8, `lg` 16), spacing, and compact font-size (`1`–`4` = 10–13) scales; the web-only heading and display sizes above it (`font-size-display`: `heading` 15, `title` 17, `display-sm` 20, `display` 24, `display-lg` 40, as `--font-size-<name>`; Apple uses system text styles); palette accents per mode; semantic roles per mode, including `backdrop`, the panel `shadow`, and the `popover` and `dialog` elevations (`--shadow-popover`, `--shadow-dialog`) |
| `design/icons.json` | The icon vocabulary: kebab-case `id`, optional browser `glyph` and `sfSymbol` name, and the `fallback` id; and `glyphs`, our own drawings: name → SVG path data in a 24×24 box, stroked with `currentColor` at width 2 (round caps and joins), never filled. Validation keeps each path to path-data characters and rejects an unknown or unused drawing |
| `design/countries.json` | Country reference data: one row per ISO 3166-1 code with alpha-3, numeric, calling codes, IANA zones, and currencies, plus date order, mobile number, and postal facts where cited (see [Country reference data](#country-reference-data)) |
| `crates/lwy-design-tokens` | Parses, validates, resolves, and renders the three resources (embedded at compile time) |
| `crates/lwy-design-tokens/src/bin/lwy_design_gen.rs` | `lwy-design-gen <output>` writes to stdout. Supply `--out <path>` or a positional path to write a file. |
| `crates/lwy-i18n` | The i18n generator: validates a repository's catalogs and renders its TypeScript, xcstrings, and Swift outputs; `lwy-i18n generate\|check` (see [Generated i18n](#generated-i18n)) |
| `crates/lwy-codegen` | The contract generator: Rust types (`serde` + `schemars::JsonSchema`) → TypeScript types and Swift `Codable` structs, plus decode fixtures (see [Generated contracts](#generated-contracts)) |
| `crates/lwy-wire` | The kits' wire contracts (error body, extension host HTTP shapes, `NavGroup`, host bridge `lwy.host.v1`, the records listing) and `lwy-wire-gen <output> <path>` |

## Outputs

| Output | Renders | Consumer expectation |
| --- | --- | --- |
| `css` | Standalone CSS custom properties (`:root`, `[data-palette]`, explicit and system dark), plus `--palette-swatch-<palette>` (each palette's light accent, for a palette picker) | Loaded by any page; no Tailwind directives |
| `swift` | `TokenRole` and `LwyTokens` (colors per palette and scheme, radius, spacing) | The module defines `AppPalette` with one case per palette |
| `kotlin` | `LwyGeneratedTokens.Light` and `.Dark` hold default-palette ARGB colors, `.palettes` lists each palette's accents, and `.Radius` and `.Space` hold integer dp values | Plain Kotlin in `dev.learnwy.app.ui.theme` |
| `icons-rust` | A serde `Icon` enum of every id, `ALL`, and `as_str` | The crate depends on `serde` with `derive` |
| `icons-ts` | `Icons`, `IconName`, and `resolveIcon` for the ids with a browser glyph | — |
| `icons-glyphs` | `ICON_GLYPHS`, id → its drawing's path data | A sibling `icons.ts` (the `icons-ts` output) exporting `IconName`; the component draws each path in a `0 0 24 24` `<svg>` |
| `icons-swift` | `AppIcon` (case names are camelCase ids, also the raw values) with `systemImage` and `image` | SwiftUI |
| `countries-ts` | `countries`, `CountryCode`, `countrySources`, and the `Country` types | — (`@learnwy/presentation/countries` wraps it) |
| `countries-swift` | `Country.all` and the `Country`, `CountryPhone`, `CountryPostal` types | Foundation only (`LwyCore`) |

```sh
cargo run --bin lwy-design-gen -- css ../web/packages/presentation/src/tokens.css
cargo run --bin lwy-design-gen -- kotlin --out LwyGeneratedTokens.kt
cargo run --bin lwy-design-gen -- --list
```

A path-dependent consumer (`lwy-design-tokens = { path = ".../libs/design/crates/lwy-design-tokens" }`)
can call `Output::render` directly, which is how a product keeps its own generator verb and a
committed-equals-fresh test per generated file. Generated files stay out of the consumer's
formatters and linters; that test owns their bytes.

## Change a resource

Edit the JSON, run `make check` here, then regenerate every consumer and run its tests. Today
that is three steps after the consumers bump their `libs/design` pointer: `pnpm run generate` in
`libs/web` (`tokens.css`, the web app's icon tables, `countries.generated.ts`), `make generate` in
`libs/apple` (`Tokens.swift`, `AppIcon`, `Countries.generated.swift`), and
`lwy handbook icons --apply` in lwy (the Rust `Icon` enum).
Each consumer's committed-equals-fresh test fails until its step is done. Never
rename an id or change a glyph casually: a rename is a breaking change for every client that
stores or exchanges the id. Adding an id is compatible: a client without a glyph for it shows
the fallback.

## Country reference data

`design/countries.json` holds facts, never names: a client names a country with
`Intl.DisplayNames` (browser) or `Locale.localizedString(forRegionCode:)` (Apple) in the
reader's language. Every field comes from one pinned upstream file, listed in the resource's
`sources` (validated: each field has exactly one source):

| Field | Source |
| --- | --- |
| `alpha2` | ISO 3166-1, as listed by the IANA tz database's `iso3166.tab` (tzdb 2026c): 249 codes |
| `alpha3`, `numeric` | Unicode CLDR 48.2 `supplementalData.xml` `territoryCodes` (ISO 3166-1) |
| `currencies` | CLDR 48.2 `currencyData`: current legal tender (no `to` date, not `tender="false"`), the region's first currency first |
| `timeZones` | IANA tz database `zone.tab` (tzdb 2026c), every zone of the country |
| `callingCodes`, `phone` | Google libphonenumber v9.0.41 `PhoneNumberMetadata.xml` (`countryCode` follows the ITU-T E.164 assignments): `nationalPrefix`, the fixed-line and mobile `possibleLengths`, the mobile `nationalNumberPattern` and `exampleNumber`; `mobileNationalForm` records whether the mobile `numberFormat` carries `$NP$FG` |
| `postal` | Google libaddressinput `countryinfo.txt` (commit `81eb962`): `zip`, the `zipex` examples that match it, and `posturl` (the national postal operator's lookup) |
| `dateOrder` | CLDR short date patterns of the main locale (zh-CN, ja-JP `y/M/d`; en-US `M/d/yy`; en-GB, de-DE day first) |

Coverage: codes, currencies, and zones for all 249 rows, except where the source has none (no
zone for BV and HM, no legal tender for AQ); calling codes for 242 (libphonenumber has no
territory for AQ, BV, GS, HM, PN, TF, UM). Phone, postal, and date order are filled for CN, US,
GB, JP, and DE only; a field without a cited source is absent, never guessed. The NANP does not
separate mobile numbers: libphonenumber's US mobile pattern equals its fixed-line pattern.
Patterns are written for both ECMAScript `RegExp` and ICU (`NSRegularExpression`); each client's
tests compile them and match every example.

To refresh, fetch the same files at newer pinned releases, update the rows and `sources`
together, run `make check`, and regenerate the consumers (above).

## Generated i18n

Every user-facing string of every lwy repository comes from an i18n catalog, and every file that
carries one is generated by `lwy-i18n`. This repository owns the mechanism; the catalogs and the
manifest stay in the product.

**Catalog.** `<name>.strings.json` beside the module it serves (a repository catalog such as
lwy's `design/strings.json` keeps its place). Version 1 files are the same shape without the
optional fields.

```json
{
  "version": 2,
  "source": "en",
  "languages": ["en", "zh-Hans"],
  "namespace": "utilities",
  "export": "utilityMessages",
  "include": ["registry/registry.strings.json"],
  "strings": {
    "copy.failed": {
      "en": "Copy failed: {reason}",
      "zh-Hans": "复制失败：{reason}",
      "params": { "reason": "string" },
      "note": "Shown under the copy button.",
      "apple": "legacy.copyFailed",
      "keep": true
    }
  }
}
```

| Field | Meaning |
| --- | --- |
| `strings` key | `^[a-z][A-Za-z0-9]*([./-][A-Za-z0-9]+)*$` (`/` because feature ids contain it); one owner per output |
| `<lang>` | Every listed language, non-empty; no fallback to the source text |
| `{name}` | A placeholder; every language uses the same set. `{{` and `}}` are literal braces |
| `{n, plural, one {# file} other {# files}}` | A plural block: CLDR categories (`zero`, `one`, `two`, `few`, `many`, `other`), `other` required, `#` is the count, `{name}` allowed in a branch; no nesting, and braces inside a block are structural. Each language picks its own categories (`zh-Hans` uses `other` alone). The selector is an `int` |
| `params` | Optional types: `string` (default; `int` for a plural selector), `int`, `number`; must name exactly the placeholders |
| `note` | For translators; the xcstrings `comment` |
| `apple` | The Apple key(s) or Info.plist key the entry is published under instead of `<namespace>.<id>` |
| `keep` | Exempt from the unused-key check (text chosen at run time) |
| `namespace` | Prefix of the keys in Apple outputs |
| `export` | The TypeScript export (default `<camelName>Messages`) |
| `include` | Catalogs whose dictionaries the TypeScript module spreads first |

**Outputs.**

- **Web.** A catalog generates the sibling `<name>.strings.ts`: `export const <export> =
  { "English": "中文", ... } as const satisfies TranslationDictionary`, so `useI18n(<export>)`
  and `t('English')` call sites stay. The English text is unique in each module including its
  includes.
- **`[[web.single]]`.** Renders one catalog as a keyed module (lwy's `shell-strings.ts`); it does
  not interpret plural blocks.
- **`[[apple]]`.** Renders a whole `Localizable.xcstrings` (Xcode's formatting,
  `extractionState` `manual`; set `SWIFT_EMIT_LOC_STRINGS: NO`), optional Swift accessors
  (`<Type>Key` enum and `<Type>.<key>` accessors in a file named `*StringKeys.swift`), and one
  `InfoPlist.xcstrings` per `[[apple.infoplist]]`. Its `shared` catalogs (a web shell catalog)
  join only as `aliases` targets, so a key no Apple source shows is not published, and keys its
  `contracts` list counts as used.
- **`[[titles]]`.** Adds titles owned by keyed TOML files (`[[features]].title` in
  `package.toml`) as `feature.<id>`.
- **`[[kit]]`.** Renders a kit's key contract (`{"keys": [...]}`) as a Swift enum in a file
  named `*StringKey.swift` and fails on a key no kit source names.
- **Plurals.** A plural block stays as written in a TypeScript dictionary (`translate` in
  `@learnwy/presentation` picks the branch with `Intl.PluralRules`) and becomes a
  `substitutions` plural variation in xcstrings (`%#@n@`, the selector as `%arg`), which the
  Swift accessor formats with its `Int` argument.
- Every generated file says "Generated" and "Do not edit" in its first lines; exclude it from
  formatters and linters (`!**/*.strings.ts` in Biome).

**Manifest.** `i18n.toml` at the repository root; every path is relative to it. The field
reference is the module documentation of `crates/lwy-i18n/src/manifest.rs`.

```toml
[audit]
include = ["apps/lwy/src/features/utilities/**"]  # while migrating; default everything

[[web]]
catalogs = ["apps/lwy/src/**/*.strings.json"]
runtime = "@learnwy/presentation"   # where TranslationDictionary is imported from
sources = ["apps/lwy/src/**/*.ts", "apps/lwy/src/**/*.tsx"]

[[allow]]
paths = ["docs/learn/**"]
class = "content"               # content, fixture, generated, vendor, or baseline
reason = "Lesson prose is content, not UI text."
```

**Check.** `lwy-i18n check` fails when any of these holds:

- A generated file differs from a fresh render.
- The audit finds CJK text (U+3400–4DBF, U+4E00–9FFF, U+F900–FAFF, U+20000–2FA1F,
  U+3000–303F, U+FF00–FFEF) in any file of `[audit] include` other than catalogs, title
  sources, and outputs.
- A hand-written `*messages*.ts` or `*.words.ts`, or a `*.fixture.*`/`*.content.*` file
  without an `[[allow]]`, is present.
- An `[[allow]]` matches no file.
- A kit contract key is missing.
- A key is unused (no source spells its English text as a string literal, or its Swift
  accessor).
- An English source text writes a plural as a letter then `(s)` or `(es)`
  (`{count} file(s)`) and `i18n-plural-baseline.txt` beside `i18n.toml` does not list it as
  `<catalog>\t<key>`.

A baseline line that is no longer a hit fails too, so the baseline only shrinks; no command
writes it, and a missing file is an empty baseline.

**Wire it into a repository.** Every repository runs the generator from this workspace with the
same Makefile pattern, and `make check` runs `i18n-check`:

```make
LIBS := $(abspath $(CURDIR)/../../libs)   # libs/ relative to the repository
I18N := cargo run --quiet --manifest-path $(LIBS)/design/Cargo.toml --bin lwy-i18n --

i18n: ## Regenerate every i18n output from its catalog
	$(I18N) generate
i18n-check: ## i18n outputs equal a fresh render; audit and unused keys pass
	$(I18N) check
```

`lwy-i18n --list` prints each output and its source. The lint side (Biome
`no-cjk-literal`/`no-handwritten-i18n`, SwiftLint `no_cjk_literal`/`no_cjk_comment`/
`no_raw_l10n_key`) lives in lwy-standards and is enabled per folder as catalogs land.

## Generated contracts

A wire shape that crosses languages is a Rust type here (or in the product that owns it) and is
generated everywhere else. `lwy-codegen` reads a bundle of `JsonSchema` types in the serialize
contract and renders TypeScript (`export interface`; a string union and a `<name>Values` list per
enum) and Swift (`Codable, Equatable, Sendable` structs with `CodingKeys`, `String` raw-value
enums, `JSONValue` for "any JSON").

An internally tagged enum (`#[serde(tag = "…")]`, struct or unit variants) becomes one
`<Name><Tag>` interface per variant and their union in TypeScript, and per-variant structs under
an associated-value enum in Swift. Anything outside objects, string enums, tagged unions,
scalars, arrays, string-keyed maps, nullable values, and "any JSON" is refused at generation
time.

| `lwy-wire-gen` output | Contents | Consumer |
| --- | --- | --- |
| `daemon-ts`, `daemon-swift` | `ErrorBody`/`ErrorCode`, the extension registry, snapshot, scoped token, extension events, `NavGroup` | `@learnwy/host` (`daemon-wire.generated.ts`), `LwyDaemon` (`DaemonWire.generated.swift`) |
| `host-ts`, `host-swift` | `lwy.host.v1`: methods, presentation, call init and result, clipboard and download content (`HostContent`, `HostDownloadOutcome`), events, wire messages | `@learnwy/host` (`host-wire.generated.ts`), `LwyWorkspace` (`HostWire.generated.swift`) |
| `offline-cache-swift` | The offline extension cache layout (`offline_cache`): root, bundles directory, staging prefix, registry file, `OfflineCachePaths` | `LwyWorkspace` (`OfflineCacheWire.generated.swift`); lwy's installer uses the Rust module |
| `records-ts` | The records route's listing (`records`): `RecordListing`, `RecordEntry` | `@learnwy/host` (`records-wire.generated.ts`, read by `@learnwy/ui`'s records client); lwy's records handler uses the Rust types. No Swift output: no Apple client reads records |
| `daemon-fixtures`, `host-fixtures`, `offline-cache-fixtures`, `records-fixtures` | Values as Rust serializes them (first key `_generated`) | each kit's decode and parity tests |

A product's own contracts use `lwy-codegen` from its own crate (lwy: `lwy-contracts`, `lwy
handbook contracts --apply`). To add a contract:

1. Define the type with `JsonSchema`.
2. Add it and a fixture to the bundle in `crates/lwy-wire/src/bundles.rs`.
3. Regenerate every consumer (`pnpm run generate` in libs/web, `make generate` in libs/apple).
4. Delete the hand-written mirror.

Each consumer's committed-equals-fresh test fails until it is regenerated.

## Glossary

Terms used above and in the `lwy-codegen` semantic pipeline, grounded in this repository:

- **Design token** — A named value in `design/tokens.json`: primitive palette colors, radius
  (`sm` 6, `md` 8, `lg` 16), spacing and font scales, plus semantic roles (for example
  `backdrop`, `--shadow-popover`). `lwy-design-tokens` validates, resolves, and renders the same
  tokens to every output; the resources are embedded at compile time.
- **Wire contract** — A message shape that crosses languages, declared once as a Rust type with
  `serde` and `schemars::JsonSchema` (in `lwy-wire` here, or in the owning product crate) and
  rendered to TypeScript/Swift plus decode fixtures by `lwy-codegen` and `lwy-wire-gen`. The
  `lwy.host.v1` bridge and the records listing are examples.
- **i18n catalog** — A `<name>.strings.json` file beside the module it serves (version 2 shape:
  `source`, `languages`, `strings`), validated and rendered by `lwy-i18n`. Catalogs and the root
  `i18n.toml` manifest stay in the product that owns the strings.
- **xcstrings** — Apple's Xcode String Catalog format, a JSON `Localizable.xcstrings` file.
  The `[[apple]]` output of `lwy-i18n` is written in Xcode formatting with
  `extractionState` `manual`; `[[apple.infoplist]]` additionally emits one
  `InfoPlist.xcstrings`.
- **Semantic codegen** — The `semantic/` pipeline inside `lwy-codegen`: source-neutral
  structural contracts are validated into plans (validation never emits target source), then
  feature-gated renderers (`semantic-typescript`, `semantic-swift`, `semantic-rust`,
  `semantic-kotlin`, `semantic-cpp`) emit code. It is separate from the JsonSchema-bundle
  renderer described in [Generated contracts](#generated-contracts).
- **Ordinary representation** — In that pipeline, the plain native representation of ordinary
  types (scalars, arrays, lists, tuples, sums, maps) using the target's own owners, as admitted
  by a renderer (for example Kotlin's "ordinary representation admission"); derived operations
  require a selected implementation instead.
- **Witness** — Concrete target-side evidence an emitter requires and registers for a shape: an
  exact public `Eq`/`Hash`/`Value`/element witness proving a type can be keyed, stored, hashed,
  retained, or constructed. Witnesses bind a logical graph node to a real target owner; a shape
  without one is rejected at admission.
- **Confinement** — A path or identifier restricted to a declared module/artifact root.
  Confined artifact paths reject empty/`.`/`..` segments, backslashes and drive colons,
  traversal, control characters, and reserved device names (`CON`, `PRN`, `AUX`, `NUL`,
  `COM1`–`COM9`, `LPT1`–`LPT9`) in
  `crates/lwy-codegen/src/semantic/validate/core/values.rs`; target module roots carry
  these confined logical paths.

## Gates

```sh
make check   # rustfmt check, Clippy with warnings denied, crate tests (incl. standards parity and the i18n golden test)
```

Requirements: a Rust toolchain and `libs/standards` checked out next to this repository.

## Versions

Annotated tags `v<major>.<minor>.<patch>`. Consumers record the tag in their submodule pointer.

## Cancel hosted daemon calls

`lwy.host.v1` accepts an additive `cancel` message carrying the original request `id` and
`callKey`. Keys are opaque, at most 80 printable ASCII bytes, and never HTTP fields or stored
identities. Updated hosts echo the optional key; legacy callers keep their existing arguments.
Older hosts ignore cancellation and provide local reply suppression only, so remote cancellation
requires updated web/native hosts together with the page kit.

The Rust `HostCancel`, optional `HostRequest.call_key` / `HostReply.call_key`, and
`HostMessageKind::Cancel` generate the matching TypeScript and Swift shapes and parity fixtures.
Semantics:

- Unknown or completed cancels start no work.
- Hosts validate positive JavaScript-safe ids and match keys within the admitted document
  generation.
- The execution cap is preserved across replacement generations.
- A cancel is one-way: it has no result and no acknowledgement.
