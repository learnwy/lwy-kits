# lwy-standards

Formatters, linters, editor and commit conventions shared by every lwy repository. A repository
that adopts these files formats and lints exactly like every other one; it may tighten a rule
or record an explicit, shrinking baseline, never loosen a rule. This repository has no
dependencies on any other lwy repository.

It is consumed by path: the composition root mounts it at `libs/standards`, next to the
products (`lwy/`, `self/`, `work/...`). Paths below are written from a product checked out
beside `libs/`.

| Directory | Contents |
| --- | --- |
| `editorconfig/` | `.editorconfig` restating the formatter settings for editors |
| `rust/` | `rustfmt.toml`; `workspace-lints.toml`, the Clippy `[workspace.lints]` preset |
| `biome/` | `biome.json`: Biome formatter and linter for TypeScript, JavaScript, JSON, and CSS |
| `tsconfig/` | `tsconfig.json`: the base compiler options for browser TypeScript |
| `swift/` | `.swiftformat` (layout) and `.swiftlint.yml` (what formatting cannot express) |
| `git/` | `commit-convention.md`: types, scopes, trailer, branch names |
| `agents/` | `AGENTS.fragment.md`: the gate, no-UI-test, and derived-data rules for an agent guide |
| `fixtures/` | Inputs for the self-check; `fixtures/rejected/` must fail |

## Adopt each tool

**Editor.** Copy `editorconfig/.editorconfig` to the repository root.

**Rust.** rustfmt has no `extends`, so copy `rust/rustfmt.toml` next to the workspace
`Cargo.toml` and keep it equal with a test that compares the two files. Copy the tables of
`rust/workspace-lints.toml`, from the first `[workspace.lints` line to the end, into the
workspace root `Cargo.toml`; add `[lints]` / `workspace = true` to every member; keep the copy
equal with a substring test. The gate is
`cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --all -- --check`.
(`lwy/source/cli/tests/standards-parity.rs` is the reference implementation of both tests.)

**TypeScript and JavaScript.** Pin `@biomejs/biome` (2.5.14) as an exact devDependency and add a
`biome.jsonc` that only scopes inputs:

```jsonc
{
  "extends": ["../../libs/standards/biome/biome.json"],
  "files": { "includes": ["packages/**", "!**/dist", "!**/node_modules"] }
}
```

Add `"lint": "biome lint --error-on-warnings ."` and `"format:check": "biome format ."` to
`package.json` and run both from `make check`. Exclude generated files and test-fixture bytes.
Record existing violations as `overrides` entries that turn one rule off for exactly the files
that violated it, each with a comment; never turn a rule off for the whole repository.

**tsconfig.** In each package: `"extends": "<relative path>/libs/standards/tsconfig/tsconfig.json"`,
then add only what the package needs (`include`, and options such as
`allowImportingTsExtensions`).

**Swift.** Run `swiftformat --lint --base-config <libs/standards>/swift/.swiftformat <paths>`;
a local `.swiftformat` may add `--exclude` lines. Add a local `.swiftlint.yml` that starts with
`parent_config: <relative path>/libs/standards/swift/.swiftlint.yml`, run
`swiftlint lint --strict`, and record existing violations either as exact names in the rule's
`excluded` list or in a `swiftlint --write-baseline` file applied with `--baseline`, with a
comment in the local config. Tool versions: SwiftFormat 0.63, SwiftLint 0.65.

**Commits.** Follow `git/commit-convention.md`.

**Agent guide.** Paste `agents/AGENTS.fragment.md` into the repository's `AGENTS.md`, adjusting
the paths to where `libs/standards` sits relative to it.

## Self-check

```sh
make check
```

It runs rustfmt and Clippy on `fixtures/rust` (and checks the fixture carries the preset
verbatim), Biome and `tsc` on `fixtures/biome`, and SwiftFormat and SwiftLint on
`fixtures/swift`; each must pass unchanged. It also checks that this repository's own
`.editorconfig` equals `editorconfig/.editorconfig`. Each tool must also reject its fixture under
`fixtures/rejected/`, which proves the configuration is actually applied. Requirements: a Rust
toolchain, Node (Biome and TypeScript are pinned in `package.json`; `make` runs `npm ci`), and
`swiftformat` and `swiftlint` on `PATH`.

## Versions

Annotated tags `v<major>.<minor>.<patch>`. A change that makes previously accepted code fail is
a minor version bump while below 1.0, and lands only after every consumer passes with it.
