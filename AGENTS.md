# AGENTS.md — lwy-design

## E2E and application-launch tests are forbidden

Never run end-to-end (E2E) tests here: CLI/API E2E suites (including `api_e2e`), browser
journeys through the full application, native UI launch tests, XCTest/XCUITest UI runners, and
`app-ui-probe`. Do not launch the application or a synthetic application host to verify a
change, even with isolated data or a temporary HOME.

- Use only static checks and unit/package tests.
- Before any aggregate such as `make test`, `make check`, `web-test`, `app-test`, or
  `libs-check`, inspect its invoked targets; skip it if it includes forbidden tests, run the
  permitted subset, and report omitted coverage.
- Never rename, wrap, delegate, or retry a forbidden test to bypass this rule.
- General requests to verify, finish a milestone, or resume a goal do not authorize these tests.
- This restriction takes precedence over gate lists and test instructions elsewhere in this
  repository.

## Scope and ownership

Owns the design-token, icon, and country resources under `design/` and the crates behind them:
`lwy-design-tokens` (validates and renders them), `lwy-i18n` (validates every repository's
catalogs and generates their outputs), `lwy-codegen` (Rust types → TypeScript and Swift), and
`lwy-wire` (the kits' wire contracts; see `README.md`).

It holds vocabularies and mechanisms only, never product features, wording, or personal or
organizational content, and depends on no product or kit. Products consume it by path; i18n
catalogs and their `i18n.toml` stay in the products. `lwy-i18n`'s test fixtures are copies of
public lwy files; a test never reads a product.

## Resource changes and generated files

A resource change is a contract change for every client: keep ids stable; never change a
rendered value or glyph as a side effect of another task; regenerate every consumer's
committed outputs in the same change set that consumes the new version. Every public item of
the crate carries docs (`#![deny(missing_docs)]`).

Generated files are excluded from formatters and linters; their generator and its
committed-equals-fresh test own those bytes.

## Formatting, linting, and gates

Format and lint with the shared `lwy-standards` configurations in `../standards`; do not
hand-format to a competing style, add a second formatter, or loosen a shared rule locally. A
repository may tighten a rule or record an explicit, shrinking baseline with a comment.

| Language | Format | Lint |
| --- | --- | --- |
| Rust | `cargo fmt --all -- --check` with `rustfmt.toml` copied from `../standards/rust/` | `cargo clippy --workspace --all-targets -- -D warnings` with the `[workspace.lints]` preset |

Run `make check` after the last change. A completion claim names each gate and its real exit
status; a piped command must not hide the status it reports.

## Commits

Commits follow `../standards/git/commit-convention.md`, including the active agent's
`Co-Authored-By: <agent> <model> <email>` trailer.
