# AGENTS.md — lwy-design

This repository owns the design-token, icon, and country reference resources under `design/`
and the `lwy-design-tokens` crate that validates and renders them, the `lwy-i18n` crate that
validates every repository's i18n catalogs and generates their outputs, the `lwy-codegen`
contract generator (Rust types → TypeScript and Swift), and `lwy-wire`, the kits' wire
contracts (see `README.md`). It
holds vocabularies and mechanisms only, never product features, wording, or personal or
organizational content, and it depends on no product or kit. Products consume it by path; i18n
catalogs and their `i18n.toml` stay in the products. `lwy-i18n`'s test fixtures are copies of
public lwy files; a test never reads a product.

A resource change is a contract change for every client: keep ids stable, never change a
rendered value or glyph as a side effect of another task, and regenerate every consumer's
committed outputs in the same change set that consumes the new version. Every public item of the
crate carries docs (`#![deny(missing_docs)]`).

## Formatting, linting, and gates (from lwy-standards)

This repository formats and lints with the shared configurations in `../standards`. Do not
hand-format to a competing style, add a second formatter, or loosen a shared rule locally; a
repository may tighten a rule or record an explicit, shrinking baseline with a comment.

| Language | Format | Lint |
| --- | --- | --- |
| Rust | `cargo fmt --all -- --check` with `rustfmt.toml` copied from `../standards/rust/` | `cargo clippy --workspace --all-targets -- -D warnings` with the `[workspace.lints]` preset |

Generated files are excluded from formatters and linters; their generator and its
committed-equals-fresh test own those bytes.

Run `make check` after the last change. A completion claim names each gate and its real exit
status; a piped command must not hide the status it reports.

Commits follow `../standards/git/commit-convention.md`, including the active agent's
`Co-Authored-By: <agent> <model> <email>` trailer.
