# AGENTS.md — lwy-standards

This repository owns the formatter, linter, editor, and commit conventions every lwy repository
adopts (see `README.md`). It has no dependencies on any other lwy repository and holds
configuration and fixtures only, never personal or organizational content.

A change to a configuration changes how every adopting repository formats and lints. Make it
deliberately: update the fixtures so `make check` proves the new behavior, say in the commit body
which repositories it affects, and keep `fixtures/rejected/` rejecting what the rule exists to
catch. Never loosen a rule to make an adopting repository pass; that repository records a
baseline instead.

## Formatting, linting, and gates (from lwy-standards)

This repository formats and lints its fixtures with its own configurations. Do not hand-format
to a competing style, add a second formatter, or loosen a shared rule locally; a repository may
tighten a rule or record an explicit, shrinking baseline with a comment.

| Language | Format | Lint |
| --- | --- | --- |
| Rust | `cargo fmt --all -- --check` with `rustfmt.toml` copied from `rust/` | `cargo clippy --workspace --all-targets -- -D warnings` with the `[workspace.lints]` preset |
| TypeScript / JavaScript / JSON / CSS | `biome format` extending `biome/biome.json` | `biome lint --error-on-warnings` |
| Swift | `swiftformat --lint --base-config swift/.swiftformat` | `swiftlint lint --strict` with `parent_config` pointing at `swift/.swiftlint.yml` |

Rust source files are snake_case with plain `mod` declarations and the 2018 `foo.rs` + `foo/`
layout; `rust/file-names-check.sh` and the Clippy `mod_module_files` lint enforce both.

Generated files are excluded from formatters and linters; their generator and its
committed-equals-fresh test own those bytes.

Run the repository's gates (`make check`, `make test`, and the platform targets it names) after
the last change. A completion claim names each gate and its real exit status; a piped command
must not hide the status it reports.

Agents run unit and package tests only, never launch the applications. Every `xcodebuild` passes a
never-indexed `-derivedDataPath` (a directory containing `.metadata_never_index`), never the
default DerivedData, and build products are removed when the task ends.

Commits follow `git/commit-convention.md`, including the active agent's
`Co-Authored-By: <agent> <model> <email>` trailer.

## This repository

`make check` is the gate: rustfmt and Clippy on `fixtures/rust`, Biome and `tsc` on
`fixtures/biome` and `fixtures/tsconfig`, SwiftFormat and SwiftLint on `fixtures/swift`, each
tool rejecting its fixture under `fixtures/rejected/`, the repository's own `.editorconfig`
equal to `editorconfig/.editorconfig`, and `release/test.sh` (the release script against fixture
repositories). Every lwy library tags with `release/release.sh` (see the README).
