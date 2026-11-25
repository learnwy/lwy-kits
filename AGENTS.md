# AGENTS.md — lwy-apple

## E2E and application-launch tests are forbidden

Agents must not run end-to-end (E2E) tests in this repository. This includes CLI/API E2E
suites (including `api_e2e`), browser journeys through the full application, native UI
launch tests, XCTest/XCUITest UI runners, and `app-ui-probe`. Do not launch the application
or a synthetic application host to verify a change, even with isolated data or a temporary HOME.

Use static checks and unit/package tests that do not perform those actions. Before running
an aggregate such as `make test`, `make check`, `web-test`, `app-test`, or `libs-check`, inspect
its invoked targets; do not run it if it includes forbidden tests. Run the permitted subset
and report the omitted coverage. Never rename, wrap, delegate, or retry a forbidden test to
bypass this rule. General requests to verify, finish a milestone, or resume a goal do not
authorize these tests. This restriction takes precedence over gate lists and test instructions
elsewhere in this repository.


This repository owns the shared Swift package `LwyKit` (see `README.md`). It holds mechanisms and
vocabularies only, never product features, catalogs, wording, or personal or organizational
content, and it depends on no product. A file that originated in a personal or organizational
repository never moves here; write the generic mechanism from public sources instead.

Products consume the kit by path (`libs/apple/LwyKit`). Preserve every public symbol a product
uses when moving implementation, and keep the observable contracts stable: the preference
storage keys (`lwy.appLanguage`, theme, palette, layout), the embedded presentation hint grammar,
the rendered token values, the registry's group and order rules, alias resolution, and the
unsaved-draft guard. A breaking change lands in two steps (add, migrate every product, remove).

The kit never compiles a product's catalog, strings, or session state in: the product injects
its catalog (`ClientFeatureCatalog`), registers its string bundle (`L.register(bundle:)`), and
keeps its session state in `ClientSessionAttachment`s. Daemon HTTP is a kit mechanism: every
request, the kit's and a product's, goes through `LwyDaemon.DaemonClient`, and the
`no_raw_url_session` SwiftLint rule rejects a hand-rolled `URLSession` call. The other kit
primitives are owned the same way (README, "Foundations"): a failure reaches the screen only as a
`UserFacingError` (`no_localized_description`), the Keychain only through `KeychainStore`, the
time only through an injected `LwyClock` (`no_ambient_clock`), a shown time only through `Fmt`
with the app's locale (`no_relative_time_format`), sizes and colors only through
`LwyTokens`/`.token(_:)`/`AppIcon` (`no_literal_font_size`, `no_literal_spacing`,
`no_literal_corner_radius`, `no_raw_color`), and logs only through `LwyLog.kit`/`LwyLog.app`
(`no_log_subsystem_literal`, `no_empty_catch`). Each product's `.swiftlint.yml` mirrors these
rules. `LwyTestStrings` is a synthetic catalog for the
kit's own tests and is not a product. Tests use synthetic values and isolated `UserDefaults`
suites; they never assemble a product scene or start capture services.

## Formatting, linting, and gates (from lwy-standards)

This repository formats and lints with the shared configurations in `libs/standards`. Do not
hand-format to a competing style, add a second formatter, or loosen a shared rule locally; a
repository may tighten a rule or record an explicit, shrinking baseline with a comment.

| Language | Format | Lint |
| --- | --- | --- |
| Rust | `cargo fmt --all -- --check` with `rustfmt.toml` copied from `libs/standards/rust/` | `cargo clippy --workspace --all-targets -- -D warnings` with the `[workspace.lints]` preset |
| TypeScript / JavaScript / JSON / CSS | `biome format` extending `libs/standards/biome/biome.json` | `biome lint --error-on-warnings` |
| Swift | `swiftformat --lint --base-config libs/standards/swift/.swiftformat` | `swiftlint lint --strict` with `parent_config` pointing at `libs/standards/swift/.swiftlint.yml` |

Generated files are excluded from formatters and linters; their generator and its
committed-equals-fresh test own those bytes.

Run the repository's gates (`make check`, `make test`, and the platform targets it names) after
the last change. A completion claim names each gate and its real exit status; a piped command
must not hide the status it reports.

Agents run unit and package tests only, never launch the applications. Every `xcodebuild` passes a
never-indexed `-derivedDataPath` (a directory containing `.metadata_never_index`), never the
default DerivedData, and build products are removed when the task ends.

Commits follow `libs/standards/git/commit-convention.md`, including the active agent's
`Co-Authored-By: <agent> <model> <email>` trailer.

## This repository

Only Swift applies here: `make lint` runs SwiftFormat and SwiftLint (`.swiftlint-baseline.json`
holds the findings carried from lwy with the moved files; remove an entry when its code is fixed,
never add one), `make test` runs `swift test` in `LwyKit/` (the freshness test needs `cargo`), and
`make check` runs the `.editorconfig` parity check, lwy-standards' 400-line file-length check
(`make file-length`; a generated file is exempt by its "Generated ... Do not edit" header),
`make i18n-check`, both of those, `make lint-rules`, and `make docs`. `make lint-rules` proves the
kit's custom SwiftLint rules: each file under `lint-fixtures/rejected/<rule>/` must fail with
`<rule>`, and `lint-fixtures/accepted/` (the control) must lint clean; a new custom rule adds
both. `Tokens.swift`, `AppIcon.swift`, and the `*.generated.swift` wire contracts come from
`make generate`.

The kit holds no wording. `LwyKit/i18n/keys.json` lists every key the kit's views look up;
`make i18n` (lwy-i18n, `i18n.toml`) renders it as `LwyI18n/LwyKitStringKey.swift`, and kit code
writes `L.key(.settingsAppearance)`, never a quoted key (SwiftLint `no_raw_l10n_key`; `no_cjk_literal`
and `no_cjk_comment` are on too). `make i18n-check` (in `make check`) fails on a stale enum, a
contract key no kit source names, or CJK text in the sources. Adding a key is a contract change:
add it to `keys.json`, regenerate, and add its text to every product's catalog (lwy's
`lwy-i18n check` reads this file and fails until it does).
