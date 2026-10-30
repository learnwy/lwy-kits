## Formatting, linting, and gates (from lwy-standards)

This repository formats and lints with the shared configurations in `libs/standards`. Do not
hand-format to a competing style, add a second formatter, or loosen a shared rule locally; a
repository may tighten a rule or record an explicit, shrinking baseline with a comment.

| Language | Format | Lint |
| --- | --- | --- |
| Rust | `cargo fmt --all -- --check` with `rustfmt.toml` copied from `libs/standards/rust/` | `cargo clippy --workspace --all-targets -- -D warnings` with the `[workspace.lints]` preset |
| TypeScript / JavaScript / JSON / CSS | `biome format` extending `libs/standards/biome/biome.json` | `biome lint --error-on-warnings` |
| Swift | `swiftformat --lint --base-config libs/standards/swift/.swiftformat` | `swiftlint lint --strict` with `parent_config` pointing at `libs/standards/swift/.swiftlint.yml` |

Rust source files are snake_case with plain `mod` declarations and the 2018 `foo.rs` + `foo/`
layout; `libs/standards/rust/file-names-check.sh` and the Clippy `mod_module_files` lint
enforce both.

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
