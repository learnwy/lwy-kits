## E2E and application-launch tests are forbidden

Never run CLI/API E2E (`api_e2e`), browser journeys, native UI launch tests, XCTest/XCUITest UI runners, or `app-ui-probe`. Never launch apps or synthetic application hosts, even with isolated data or a temporary HOME.

Use static and unit/package tests only. Before `make test`, `make check`, `web-test`, `app-test`, or `libs-check`, inspect invoked targets; skip aggregates containing forbidden tests, run the permitted subset, and report omitted coverage. Never rename, wrap, delegate, or retry a forbidden test to bypass. Verify/milestone/resume requests do not authorize them. It precedes gate lists and test instructions.

## Formatting, linting, and gates (from lwy-standards)

Use shared `libs/standards` configs only; no competing/second formatter or local loosening. Repositories may tighten rules or add a commented **shrinking baseline**—a temporary legacy allowlist that only shrinks. A single-language repo applies only its table row.

| Language | Format | Lint |
| --- | --- | --- |
| Rust | `cargo fmt --all -- --check` with `rustfmt.toml` copied from `libs/standards/rust/` | `cargo clippy --workspace --all-targets -- -D warnings` with the `[workspace.lints]` preset |
| TypeScript / JavaScript / JSON / CSS | `biome format` extending `libs/standards/biome/biome.json` | `biome lint --error-on-warnings` |
| Swift | `swiftformat --lint --base-config libs/standards/swift/.swiftformat` | `swiftlint lint --strict` with `parent_config` pointing at `libs/standards/swift/.swiftlint.yml` |

Rust uses snake_case, plain `mod`, and 2018 `foo.rs` + `foo/`; `libs/standards/rust/file-names-check.sh` and Clippy `mod_module_files` enforce. Keep tests out of production `.rs` files: never write inline `#[cfg(test)] mod ... { ... }` blocks or bare `#[test]` functions inside production sources; declare external `#[cfg(test)] mod tests;` backed by `<stem>/tests.rs` (or crate-level `tests/`), enforced by `lwy codecheck` (`rust-inline-tests`).

Each folder has at most 8 maintained direct-child source files (`folder-layout` in `libs/standards/folder-layout/`, mirrored by native codecheck). Subfolder files are excluded; a `foo.rs` **carrier** (module root `foo.rs`) counts toward its parent. Over cap, move whole `foo.rs`+`foo/` units into a subgroup, not split a carrier; generated files/trees marked `lwy-folder-layout-ignore` are exempt.

Use real filesystem paths and absolute `crate::<group>::<module>` internally. Private file-top `use` is normal; no module-level `pub use group::{module}` shim for old short paths. `lib.rs` may re-export concrete public/dependency types in signatures—the **facade** (public re-export surface). A `prelude` glob is only for large, stable, pervasive surfaces, not speculation.

Generated files are format/lint-exempt; their generator and committed-equals-fresh test own bytes.

After the last change, run `make check`, `make test`, and named platform targets. Completion claims name each gate's real exit status; piped commands must not hide it.

Every `xcodebuild` uses a never-indexed `-derivedDataPath` containing `.metadata_never_index`, never default DerivedData; remove build products at task end.

Commits follow `libs/standards/git/commit-convention.md`, including the active agent's `Co-Authored-By: <agent> <model> <email>` trailer.
