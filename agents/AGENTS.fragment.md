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

A folder holds at most 8 maintained source files directly (the `folder-layout` gate in
`libs/standards/folder-layout/`, mirrored by the native codecheck checker). Files in subfolders
do not count toward a folder, and a `foo.rs` carrier counts toward its own parent. When a folder
would exceed the cap, move whole `foo.rs` + `foo/` units into a subgroup rather than splitting a
carrier; generated files and trees attributed `lwy-folder-layout-ignore` are exempt.

Name the real filesystem module path at every call site; do not add a module-level
`pub use group::{module}` whose only job is to keep a pre-move short path reachable. Internal
code uses absolute `crate::<group>::<module>` paths — a private file-top `use` of that real
path is normal, a `pub use` shim is not. A library's `lib.rs` may still re-export concrete
public types and dependency types that appear in its own signatures (its public facade); a
`prelude` glob is reserved for a large, stable, pervasively-used surface, never speculative.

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
