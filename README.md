# lwy-rust

Product-neutral Rust mechanics shared by the lwy products: file writes and frontmatter editing,
bounded subprocess execution, local event streams, the terminal writer, Axum shell helpers, the outbound HTTP client
builder, and time values with the injected clock. The crates know no
product: the host passes every path, token, prefix, vocabulary, and clock value in, and owns its
event types, configuration, routes, and presentation. This repository depends on nothing but
`lwy-standards` (formatting and lint settings) and `lwy-design` (`lwy-server` answers with its
wire error body, `lwy-wire`).

It is consumed by path: the composition root mounts it at `libs/rust`, next to the products
(`lwy/code`, `self/code`, `work/code`), `libs/standards`, and `libs/design`.

| Crate | Owns |
| --- | --- |
| `crates/lwy-fs` | `atomic_write` / `atomic_write_str` and the streamed `atomic_write_with` (tmp-then-rename through a unique, exclusively created same-directory temp file, so concurrent writers of one path each rename a complete version and the last rename wins; optional mode such as `0o600` set before the first byte, the umask default otherwise; temp removed on failure); `split_document` / `join_document` (frontmatter fence split, body byte-preserved); `normalize_document`, `set_scalar`, `set_nested_scalar`, `append_to_sequence`, `ensure_key` (edits through `serde_yaml::Value`, unknown keys kept); `edit_document` with `EditOptions` and `Existing` (read, parse with the caller's format, edit, write back atomically; malformed input is an error and the file is never overwritten, a no-op edit writes nothing); `lock::FileLock` (`open` a lock file, `acquire` an open file, or lock a `directory` itself without creating a path; `Mode::{Exclusive, Shared}`; `Wait::{Never, Forever, Timeout}`; `LockError::Contended`), a kernel advisory lock the kernel releases when the holder exits or crashes. It is the one place lwy programs take a file lock: the shared Clippy configuration disallows `File::{lock, lock_shared, try_lock, try_lock_shared, unlock}` and `libc::flock` elsewhere |
| `crates/lwy-proc` | `run_bounded` (feed stdin, drain stdout/stderr, timeout kills the process group, no retries; a stream past the default 64 MiB cap is `ProcessError::OutputExceeded`, never silently cut), `run_limited` with `Limits` (timeout, per-stream cap, `Overflow::Drain` keeps draining and reports dropped bytes in the `Outcome` / `Overflow::Terminate` ends the run, optional SIGTERM-to-SIGKILL termination grace), `ProcessError::Spawn` for a start failure, and `replace_process` (exec a foreground service with stdin from an anonymous file). It is the one place lwy programs run a subprocess: the shared Clippy configuration disallows `Command::{output, status, spawn}` and `CommandExt::exec` elsewhere |
| `crates/lwy-diag` | `Event<S>` (record generic over the host's source vocabulary, opaque JSON payload), `EventSink<S>`, `NdjsonSink<S>` (bounded rolling stream, `0600`, sibling advisory lock, atomic compaction, tail reads), `NullSink`, `read_locked_snapshot` (bounded byte snapshot under the shared lock; `SnapshotError::Changed` when the stream's length moves during the read) |
| `crates/lwy-output` | `Output`, the one terminal writer every lwy program uses (the shared Clippy preset denies the print macros): `result` (one JSON document under `Mode::Json`, else text), `line`, `error`/`warning`/`hint`/`info` messages on stderr (`error: …` text, or JSON lines in JSON mode), `prompt`, `progress` (a person at a terminal only), `raw` for protocol bytes; `Settings::for_terminal(json, stderr_is_terminal, no_color)` decided by the host; a closed pipe ends output without a panic; `Capture` for tests |
| `crates/lwy-server` | `Routes`, the route builder every host route goes through: each `route`, `nest_service`, and `fallback` takes a `RouteClass` (`Public`, `Primary`, `PrimaryOrDevice`, `PrimaryOrScoped`, per method through `Access`; every credential comes from the `Authorization` header, never from a URL), and `into_router(auth)` adds one gate over the whole router that refuses an unclassified route (`500`, fail closed), answers `401` for no recognized credential and `403` for a recognized one the class does not admit (all `no-store`, each body the shared error body), and hands the admitted `Credential` to the handler as an extension; the refusal is applied inside each route, so a per-group layer such as `RequestDiagnostics::observe` still sees it; `RouteTable` lets a host enumerate every route's class in a test. `Auth` identifies a bearer (`credential`: absent, unrecognized, primary, paired device through an injected `DeviceCheck`, or scoped through an injected `ScopeCheck` returning `ScopeVerdict`; the bearer and the stored primary are compared in constant time with surrounding ASCII whitespace trimmed, and an empty token is absent; `Auth::service(ServiceToken)` reads the primary from the `X-Lwy-Service-Token` header instead, for a boundary service behind the proxy); `proxy_router` (classified routes: `PrimaryOrScoped` at or below the protected prefix, `Public` otherwise; longest-prefix upstream match, redirects never followed, paths URL normalization would change refused; `Authorization`, `Cookie`, `Proxy-Authorization`, and hop-by-hop headers never forwarded; each `Upstream`'s optional `credential` sent as `SERVICE_TOKEN_HEADER`); `ServiceToken` (redacted `Debug`, constant-time `matches`); `spa_fallback_response`; `Asset`, `find_asset`, `asset_response` (exact-match embedded table, no filesystem access), and `BinaryAsset`, `find_binary_asset`, `binary_asset_response` for byte bodies such as fonts; `RequestDiagnostics::observe(router, component)` (failed responses as `diagnostic.request` events through `lwy-diag`: static component, status class, coalesced count; never the path, query, headers, or body; host `lwy_time::SharedClock` and source injected); `ApiError` (`ApiError::new(ErrorCode, message)` with optional `detail`, `fix`, `check`): every refusal as the one JSON error body, `lwy_wire::ErrorBody` from lwy-design (re-exported with `ErrorCode`), with the status its code owns — the gate, the proxy, the SPA fallback, and the asset tables answer with it |
| `crates/lwy-http` | The one outbound HTTP client builder: `Client` (async) and `blocking::Client` (feature `blocking`), each built for a named `Purpose` from a `Policy` (`remote(timeout)`: system proxy, up to 10 redirect hops; `local(timeout)`: no proxy, redirects returned; `reverse_proxy()`: no timeout, redirects returned; `pinned(timeout, pem)` with feature `rustls`: https only, only the pinned certificate trusted, host name not checked; `with_proxy`, `with_redirects`, `with_connect_timeout`, `with_user_agent`, `with_https_only`) and an `EgressHook` that admits each target before `request`/`get`/`post` returns a `RequestBuilder` and again on every redirect hop. A refusal is `HttpError::Refused { purpose, host }` (never a path or query); `is_refused` finds one inside a `reqwest::Error`; `describe_error` reports a `reqwest::Error` as a static category (`timed out`, `connection failed`, `HTTP status 404`, …) instead of its text, which carries the request URL. `AllowOrigins::from_endpoints` admits exactly the declared endpoints' origins (scheme, host, effective port). The shared Clippy configuration disallows `reqwest::{Client, blocking::Client}::{new, builder}`, `ClientBuilder::new`, and `reqwest::{get, blocking::get}` elsewhere |
| `crates/lwy-time` | The one clock shape and the time formats. `Clock` (`now() -> SystemTime`, `Send + Sync`; `SharedClock = Arc<dyn Clock>`), `SystemClock` (the one reader of `SystemTime::now`; the shared Clippy configuration disallows `SystemClock::new` outside a host's `#[expect]`, as it does the `time` crate's `now_utc`/`now_local`), `FixedClock` (`at_unix_seconds`, `at_unix_millis`, `set`, `advance`) for tests; `unix_seconds`/`unix_millis` (0 before the epoch) and `from_unix_seconds`/`from_unix_millis`. `CivilDate` (validated proleptic Gregorian date): `from_days`/`to_days` since 1970-01-01 (Howard Hinnant's algorithms), `from_unix_seconds` (UTC), `parse` and `Display` for `YYYY-MM-DD`, `compact` (`YYYYMMDD`), `add_days`, `weekday` (`Weekday`, numbered from Monday or Sunday), `iso_week`. `DateTime` (date, hour, minute, second, millisecond of an instant at a fixed `UtcOffset`). RFC 3339: `format_unix_seconds` (`…T15:06:54Z`), `format_unix_millis` (`…T15:06:54.123Z`, JavaScript's `toISOString` shape), `format_rfc3339_seconds`/`_millis` for a `SystemTime`, `parse_rfc3339` (`T`/`t`, any fraction, `Z` or `±HH:MM`) to `UnixTime`. `duration::parse_secs` (`30m`, `1.5h` → seconds) and `duration::format_compact` (every non-zero unit, days down to seconds: `5s`, `3m4s`, `1h2m`, `2d3h`; a caller truncates first for fewer units). `UtcOffset::parse` / `FromStr` (`Z`, `UTC`, `0`, or an optionally signed `H`, `HH`, `HHMM`, `H:MM`, `HH:MM`, unsigned meaning east, at most 14:00 either way) and `Display` (`+08:00`), `minutes()`. `poll_until(step, timeout, pacer, ready)` checks until `ready` holds or the budget is spent, with a final check and no pause past the budget; the `Pacer` is `SleepBudget` (counts its pauses, reads no clock) or `ClockPacer` (measures on an injected `Clock`, so slow checks count), both pausing through a host-supplied sleep. `TimeError` (`Malformed`, `OutOfRange`). The `lwy-source-scan` repository gate rejects the civil-date constants and timestamp text in any other kit crate's production code |
| `crates/lwy-source-scan` | The source-scan gates every repository runs, as a dev-dependency: `source_files(root, trees)` (every Rust file under the trees, `target/`, `node_modules/`, and dot directories skipped; a tree with no Rust file panics, so a gate never passes by scanning nothing), `lines_where`/`lines_where_from` (comment lines are never hits), `covered`, `is_test_path`, `production_text`, `test_start`, `has_marker` (a `// lwy:<escape> <reason>` exemption needs its reason). Shapes: `pinned_collection_size` (escape `lwy:count-is-behavior`), `stringified_url_error` with `uses_outbound_client`, `renames_a_temp`, `hand_rolled_date`, `fail_open_parse` (a `toml`/`serde_json`/`serde_yaml` parse followed by `.ok()`, `.unwrap_or_default()`, `.unwrap_or(..)`, or `.unwrap_or_else(|_| ..)`; escape `lwy:fail-open`), and `blocking_in_async` with a `BlockingScan` (the host's blocking call prefixes and helpers; a call written in an `async` body outside a helper call; escape `lwy:blocking-ok`). Its `tests/repository.rs` runs the scans over this workspace |

## Use from a product

For mandatory cancellation, independent stream caps and macOS resource/group supervision, use
the additive `run_supervised` entry; see [lwy-proc's contract and example](crates/lwy-proc/README.md).
Legacy process APIs retain their existing behavior.

```toml
# The product's [workspace.dependencies]; the path is relative to its workspace root,
# here <boundary>/code/source
lwy-fs = { path = "../../../libs/rust/crates/lwy-fs" }
lwy-proc = { path = "../../../libs/rust/crates/lwy-proc" }
lwy-diag = { path = "../../../libs/rust/crates/lwy-diag" }
lwy-output = { path = "../../../libs/rust/crates/lwy-output" }
lwy-server = { path = "../../../libs/rust/crates/lwy-server" }
lwy-http = { path = "../../../libs/rust/crates/lwy-http", features = ["blocking", "rustls"] }
lwy-time = { path = "../../../libs/rust/crates/lwy-time" }
# Dev-only: the source-scan gates.
lwy-source-scan = { path = "../../../libs/rust/crates/lwy-source-scan" }
```

A product layers its vocabulary on top: for example `type Event = lwy_diag::Event<MySource>`
with a strict source enum (decoding then rejects unknown sources), its own event types and
aggregations over `read_locked_snapshot`, and its own route assembly around the `lwy-server`
helpers.

Observable contracts a change must keep: the atomic temp-file name `<file>.<random>.lwytmp` (unique per write, always ending in
`.lwytmp` so an ignore rule matches `*.lwytmp`; it replaced the fixed `<file>.lwytmp`, which
two concurrent writers shared); the event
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
