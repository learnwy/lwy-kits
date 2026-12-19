# AGENTS.md — lwy-apple

## Forbidden execution and Git

E2E/app-launch tests are forbidden: `api_e2e`, CLI and API E2E, full-app browser journeys, native UI launch tests, XCTest and XCUITest runners, and `app-ui-probe`. Never launch the app or synthetic host, even with isolated data or a temporary `HOME`.

Use static, unit, and package tests. Before `make test`, `make check`, `web-test`, `app-test`, or `libs-check`, inspect targets; skip forbidden-test aggregates and report omitted coverage. Never rename, wrap, delegate, or retry them. This precedes all gates.

No commit or push. Requested commits follow `libs/standards/git/commit-convention.md`, including `Co-Authored-By: <agent> <model> <email>`.

## Product-neutral kit contract

`LwyKit` is the product-neutral shared Swift package (see `README.md`): mechanisms and vocabularies only, never product features, catalogs, wording, personal or organizational content, or product dependencies. Never move files from such repositories; derive them from public sources.

Consume `libs/apple/LwyKit` by path; preserve public symbols and contracts: `lwy.appLanguage`; theme, palette, and layout storage; embedded presentation hint grammar; rendered token values; registry group/order; alias resolution; unsaved-draft guard. Breaking changes: add, migrate all products, remove.

Products inject `ClientFeatureCatalog`, register `L.register(bundle:)`, and own `ClientSessionAttachment`s; the kit owns no product catalogs, strings, or session state. All HTTP goes through `LwyDaemon.DaemonClient`; `no_raw_url_session` bans hand-rolled `URLSession`.

- `UserFacingError` (`no_localized_description`);
- `KeychainStore`;
- injected `LwyClock` (`no_ambient_clock`);
- `Fmt` with the app locale (`no_relative_time_format`);
- `LwyTokens`, `.token(_:)`, `AppIcon` (`no_literal_font_size`, `no_literal_spacing`, `no_literal_corner_radius`, `no_raw_color`);
- `LwyLog.kit`/`LwyLog.app` (`no_log_subsystem_literal`, `no_empty_catch`).

Product `.swiftlint.yml` files mirror these. `LwyTestStrings` is synthetic kit-test content, not product. Use synthetic values/isolated `UserDefaults`; never assemble product scenes or start capture services.

## Gates and generation

Use `libs/standards`; no competing formatter, second formatter, or local loosening. Tighten rules or record an explicit shrinking baseline with a comment. Run `swiftformat --lint --base-config libs/standards/swift/.swiftformat` and `swiftlint lint --strict` with `parent_config` pointing to `libs/standards/swift/.swiftlint.yml`. `.swiftlint-baseline.json` carries findings moved with lwy; remove fixed entries and never add one.

Generated files are format/lint-exempt; generator and committed-equals-fresh test own bytes. `Tokens.swift`, `AppIcon.swift`, and `*.generated.swift` contracts come from `make generate`; the Rust generator and `swift test` freshness check require `cargo`.

After the last change, run `make check`, `make test`, and named platform targets. Name each gate and real exit status; a pipe must not hide it. Unit/package tests only, never launches. Every `xcodebuild` uses never-indexed `-derivedDataPath` with `.metadata_never_index`, never default DerivedData; remove products when done.

`make lint` runs SwiftFormat/SwiftLint; `make test` runs `swift test` in `LwyKit/`. `make check` includes `.editorconfig` parity, 400-line `make file-length` check (`Generated ... Do not edit` header exempt), `make i18n-check`, `make lint-rules`, and `make docs` (DocC). New rules need `lint-fixtures/rejected/<rule>/` to fail with `<rule>` and clean `lint-fixtures/accepted/`.

## i18n contract

`LwyKit/i18n/keys.json` lists every kit key. `make i18n` (lwy-i18n, `i18n.toml`) renders `LwyI18n/LwyKitStringKey.swift`; use `L.key(.settingsAppearance)`, never a quoted key. SwiftLint enforces `no_raw_l10n_key`, `no_cjk_literal`, and `no_cjk_comment`.

`make i18n-check` fails on stale enums, unused contract keys, or CJK source text. Key additions are contract changes: update `keys.json`, regenerate, and add text to every product catalog. lwy's `lwy-i18n check` fails until products supply it.
