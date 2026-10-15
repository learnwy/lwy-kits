# lwy-rust

Product-neutral Rust mechanics shared by the lwy products: file writes and frontmatter editing,
bounded subprocess execution, local event streams, and Axum shell helpers. The crates know no
product: the host passes every path, token, prefix, vocabulary, and clock value in, and owns its
event types, configuration, routes, and presentation. This repository depends on nothing but
`lwy-standards` (formatting and lint settings) and `lwy-design` (`lwy-server` answers with its
wire error body, `lwy-wire`).

It is consumed by path: the composition root mounts it at `libs/rust`, next to the products
(`lwy/`, `self/`, `work/...`), `libs/standards`, and `libs/design`.

| Crate | Owns |
| --- | --- |
| `crates/lwy-fs` | `atomic_write` / `atomic_write_str` (tmp-then-rename, optional mode such as `0o600` set before the rename); `split_document` / `join_document` (frontmatter fence split, body byte-preserved); `normalize_document`, `set_scalar`, `set_nested_scalar`, `append_to_sequence`, `ensure_key` (edits through `serde_yaml::Value`, unknown keys kept); `edit_document` with `EditOptions` and `Existing` (read, parse with the caller's format, edit, write back atomically; malformed input is an error and the file is never overwritten, a no-op edit writes nothing) |
| `crates/lwy-proc` | `run_bounded` (feed stdin, drain stdout/stderr, timeout kills the process group, no retries; a stream past the default 64 MiB cap is `ProcessError::OutputExceeded`, never silently cut), `run_limited` with `Limits` (timeout, per-stream cap, `Overflow::Drain` keeps draining and reports dropped bytes in the `Outcome` / `Overflow::Terminate` ends the run, optional SIGTERM-to-SIGKILL termination grace), `ProcessError::Spawn` for a start failure, and `replace_process` (exec a foreground service with stdin from an anonymous file). It is the one place lwy programs run a subprocess: the shared Clippy configuration disallows `Command::{output, status, spawn}` and `CommandExt::exec` elsewhere |
| `crates/lwy-diag` | `Event<S>` (record generic over the host's source vocabulary, opaque JSON payload), `EventSink<S>`, `NdjsonSink<S>` (bounded rolling stream, `0600`, sibling advisory lock, atomic compaction, tail reads), `NullSink`, `read_locked_snapshot` (bounded byte snapshot under the shared lock; `SnapshotError::Changed` when the stream's length moves during the read) |
| `crates/lwy-output` | `Output`, the one terminal writer every lwy program uses (the shared Clippy preset denies the print macros): `result` (one JSON document under `Mode::Json`, else text), `line`, `error`/`warning`/`hint`/`info` messages on stderr (`error: …` text, or JSON lines in JSON mode), `prompt`, `progress` (a person at a terminal only), `raw` for protocol bytes; `Settings::for_terminal(json, stderr_is_terminal, no_color)` decided by the host; a closed pipe ends output without a panic; `Capture` for tests |
| `crates/lwy-server` | `Routes`, the route builder every host route goes through: each `route`, `nest_service`, and `fallback` takes a `RouteClass` (`Public`, `Primary`, `PrimaryOrDevice`, `PrimaryOrScoped`, `PrimaryOrScopedQuery`, per method through `Access`), and `into_router(auth)` adds one gate over the whole router that refuses an unclassified route (`500`, fail closed), answers `401` for no recognized credential and `403` for a recognized one the class does not admit (all `no-store`, each body the shared error body), and hands the admitted `Credential` to the handler as an extension; the refusal is applied inside each route, so a per-group layer such as `RequestDiagnostics::observe` still sees it; `RouteTable` lets a host enumerate every route's class in a test. `Auth` identifies a bearer (`credential`: absent, unrecognized, primary, paired device through an injected `DeviceCheck`, or scoped through an injected `ScopeCheck` returning `ScopeVerdict`; the bearer and the stored primary are compared with surrounding ASCII whitespace trimmed, and an empty token is absent); `proxy_router` (classified routes: `PrimaryOrScoped` at or below the protected prefix, `Public` otherwise; longest-prefix upstream match, redirects never followed, paths URL normalization would change refused); `spa_fallback_response`; `Asset`, `find_asset`, `asset_response` (exact-match embedded table, no filesystem access), and `BinaryAsset`, `find_binary_asset`, `binary_asset_response` for byte bodies such as fonts; `RequestDiagnostics::observe(router, component)` (failed responses as `diagnostic.request` events through `lwy-diag`: static component, status class, coalesced count; never the path, query, headers, or body; host clock and source injected); `ApiError` (`ApiError::new(ErrorCode, message)` with optional `detail`, `fix`, `check`): every refusal as the one JSON error body, `lwy_wire::ErrorBody` from lwy-design (re-exported with `ErrorCode`), with the status its code owns — the gate, the proxy, the SPA fallback, and the asset tables answer with it |

## Use from a product

```toml
# The product's [workspace.dependencies], with the path relative to its workspace root
lwy-fs = { path = "../../libs/rust/crates/lwy-fs" }
lwy-proc = { path = "../../libs/rust/crates/lwy-proc" }
lwy-diag = { path = "../../libs/rust/crates/lwy-diag" }
lwy-server = { path = "../../libs/rust/crates/lwy-server" }
```

A product layers its vocabulary on top: for example `type Event = lwy_diag::Event<MySource>`
with a strict source enum (decoding then rejects unknown sources), its own event types and
aggregations over `read_locked_snapshot`, and its own route assembly around the `lwy-server`
helpers.

Observable contracts a change must keep: the atomic temp-file name `<file>.lwytmp`; the event
wire shape (`ts`, `source`, `type`, optional `name` and `data`, `private` only when true); the
stream's lock file `<file>.lock`, compaction temp `<file>.compact.tmp`, `0600` modes, and default
64 MiB budget; the auth gate's `500 route has no auth class`, `401`, and `403` refusals; the
proxy's 1 MiB request-body cap and its `404 no upstream`,
`400 invalid upstream path`, and `502 upstream offline` responses; `lwy-proc`'s default 64 MiB
per-stream output cap. A breaking change lands in two
steps (add, migrate every product, remove).

## Gates

```sh
make check   # rustfmt check, Clippy with warnings denied, crate tests (incl. standards parity)
```

Requirements: a Rust toolchain and `libs/standards` checked out next to this repository.

## Versions

Annotated tags `v<major>.<minor>.<patch>`. Consumers record the tag in their submodule pointer.
