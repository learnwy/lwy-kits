# AGENTS.md — lwy-rust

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


This repository owns the product-neutral Rust crates `lwy-fs`, `lwy-proc`, `lwy-diag`,
`lwy-output`, `lwy-server`, `lwy-http`, `lwy-time`, and the dev-only `lwy-source-scan` (see `README.md`). It holds mechanisms only, never product event kinds, boundary or
edition names, configuration, routes, wording, or personal or organizational content, and it
depends on no product. A file that originated in a personal or organizational repository never
moves here; write the generic mechanism from public sources instead.

Products consume the crates by path (`libs/rust/crates/<crate>`). Keep the crates free of host
concerns: no environment, cwd, clock, or home-directory reads inside a crate (the host passes
paths and values in), no printing (return outcomes; the host presents them), and no global
state. Preserve every public symbol a product uses and the observable contracts listed in the
README (temp and lock file names, file modes, the event wire shape, retention budget, proxy
status codes and body cap). A breaking change lands in two steps (add, migrate every product,
remove).

At serialization boundaries keep unknown keys with a value container (`serde_yaml::Value`), and
let parse errors propagate; a malformed document is never replaced by an empty one. Tests use
synthetic fixtures and temporary directories only.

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

Only Rust applies here: `make check` runs the rustfmt check, Clippy with warnings denied, and
`cargo test --workspace` (including `crates/lwy-fs/tests/standards_parity.rs`, which keeps
`rustfmt.toml` and the Clippy preset equal to `libs/standards`, and
`crates/lwy-source-scan/tests/repository.rs`, the source scans the products also run: pinned
collection sizes, URL-carrying request errors, fail-open parses, and temp renames or date math
outside their owners). A new source-scan shape lands in `lwy-source-scan` with a rejected sample
and a passing control, never as a copy in one repository. Every public item carries docs
(`#![deny(missing_docs)]` in every crate, so an undocumented item fails the build).
