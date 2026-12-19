# AGENTS.md — lwy-rust

## E2E and application-launch tests are forbidden

Never run E2E tests here: CLI/API E2E suites (including `api_e2e`), browser journeys through
the full application, native UI launch tests, XCTest/XCUITest UI runners, or `app-ui-probe`.
Never launch the application or a synthetic host to verify a change, even with isolated data or
a temporary HOME. Use static checks and unit/package tests only.

Before aggregates (`make test`, `make check`, `web-test`, `app-test`, `libs-check`), inspect
invoked targets; skip any containing forbidden tests, run the permitted subset, and report
omitted coverage. Never rename, wrap, delegate, or retry a forbidden test. Verification or
milestone requests do not authorize these tests. This overrides other gate lists and test
instructions.

## Scope and crate boundaries

The product-neutral Rust crates are `lwy-fs`, `lwy-proc`, `lwy-diag`, `lwy-output`,
`lwy-server`, `lwy-http`, `lwy-time`, and the dev-only `lwy-source-scan` (see `README.md`).
This repo holds mechanisms only — never product event kinds, boundary/edition names,
configuration, routes, wording, or personal/organizational content — and depends on no product.
A personal/organizational-repo file never moves here; write the generic mechanism from public
sources.

Products consume the crates by path (`libs/rust/crates/<crate>`). A crate reads no environment,
cwd, clock, or home directory (host passes paths and values in), prints nothing (return
outcomes; host presents them), and keeps no global state. Preserve every public symbol a
product uses and the `README.md` contracts: temp/lock names, file modes, wire shape, retention
budget, proxy status codes, body cap. A breaking change is two steps — add, migrate every
product, remove.

At serialization boundaries keep unknown keys with `serde_yaml::Value`; parse errors propagate,
so a malformed document is never replaced by an empty one. Tests use synthetic fixtures and
temporary directories only.

## Formatting, linting, and gates

Use the shared Rust config in `libs/standards`: no competing/second formatter or local
loosening of a shared rule; a repo may tighten a rule or record an explicit shrinking baseline
with a comment. Exact gates:

- `cargo fmt --all -- --check` — `rustfmt.toml` copied from `libs/standards/rust/`;
- `cargo clippy --workspace --all-targets -- -D warnings` — the `[workspace.lints]` preset;
- `make check`.

Generated files skip formatters/linters; the generator and its committed-equals-fresh test own
those bytes. Run `make check`/`make test` after the last change (plus the platform targets they
name). A completion claim names each gate and its real exit status; a pipe must not hide it.

`make check` runs the fmt check, Clippy with warnings denied, and `cargo test --workspace`,
including `crates/lwy-fs/tests/standards_parity.rs` (keeps `rustfmt.toml` and the Clippy preset
equal to `libs/standards`) and `crates/lwy-source-scan/tests/repository.rs` — the product scans:
pinned collection sizes, URL-carrying request errors, fail-open parses, and temp renames/date
math outside their owners. New scan shapes land in `lwy-source-scan` with a rejected sample and
passing control, never copied into a product repo. Every public item is documented
(`#![deny(missing_docs)]` per crate).

Commits follow `libs/standards/git/commit-convention.md`, including the active agent's
`Co-Authored-By: <agent> <model> <email>` trailer.
