# AGENTS.md — lwy-standards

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

This repository owns the formatter, linter, editor, and commit conventions every lwy repository
adopts (`README.md`); it depends on no other lwy repository and holds configuration and fixtures
only, never personal or organizational content.

A configuration change alters how every adopting repository formats and lints; make it
deliberate: update the fixtures so `make check` proves the new behavior, say in the commit body
which repositories it affects, and keep `fixtures/rejected/` rejecting what the rule exists to
catch. Never loosen a rule so an adopting repository passes; it records a baseline instead.

## Formatting, linting, and gates (from lwy-standards)

This repository formats and lints its fixtures with its own configurations. Do not hand-format to
a competing style, add a second formatter, or loosen a shared rule locally; a repository may
tighten a rule or record an explicit, shrinking baseline with a comment.

| Language | Format | Lint |
| --- | --- | --- |
| Rust | `cargo fmt --all -- --check` with `rustfmt.toml` copied from `rust/` | `cargo clippy --workspace --all-targets -- -D warnings` with the `[workspace.lints]` preset |
| TypeScript / JavaScript / JSON / CSS | `biome format` extending `biome/biome.json` | `biome lint --error-on-warnings` |
| Swift | `swiftformat --lint --base-config swift/.swiftformat` | `swiftlint lint --strict` with `parent_config` pointing at `swift/.swiftlint.yml` |

Rust sources are snake_case with plain `mod` declarations and the 2018 `foo.rs` + `foo/`
layout; `rust/file-names-check.sh` and the Clippy `mod_module_files` lint enforce both.
Production `.rs` files must not embed inline `#[cfg(test)] mod ... { ... }` blocks or bare
`#[test]` functions; declare external `#[cfg(test)] mod tests;` backed by `<stem>/tests.rs`
(or crate-level `tests/`).

Generated files are excluded from formatters and linters; their generator and its
committed-equals-fresh test own those bytes.

Run the repository's gates (`make check`, `make test`, and the platform targets it names) after
the last change. A completion claim names each gate and its real exit status; a piped command
must not hide the status it reports.

Agents run unit and package tests only, never launch applications. Every `xcodebuild` passes a
never-indexed `-derivedDataPath` (a directory containing `.metadata_never_index`), never the
default DerivedData, and build products are removed when the task ends.

Commits follow `git/commit-convention.md`, including the active agent's
`Co-Authored-By: <agent> <model> <email>` trailer.

## This repository

`make check` is the gate: rustfmt and Clippy on `fixtures/rust`, Biome and `tsc` on
`fixtures/biome` and `fixtures/tsconfig`, SwiftFormat and SwiftLint on `fixtures/swift`, each
tool rejecting its fixture under `fixtures/rejected/`, the repository's own `.editorconfig`
equal to `editorconfig/.editorconfig`, and `release/test.sh` (the release script against fixture
repositories). Every lwy library tags with `release/release.sh` (see `README.md`).
