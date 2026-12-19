# lwy-rust

Product-neutral Rust mechanics shared by the lwy products: file writes and frontmatter editing,
bounded subprocess execution, local event streams, the terminal writer, Axum shell helpers,
the outbound HTTP client builder, and time values with the injected clock. The crates know no
product: the host passes every path, token, prefix, vocabulary, and clock value in and owns
event types, configuration, routes, and presentation. This repo depends only on
`lwy-standards` (formatting/lint settings) and `lwy-design` (`lwy-server` answers with its wire
error body, `lwy-wire`).

Consumed by path: the composition root mounts it at `libs/rust`, next to the products
(`lwy/code`, `self/code`, `work/code`), `libs/standards`, and `libs/design`.

## Glossary

- **Boundary**: the explicit interface where a product or host passes paths, values, tokens, and
  clocks into a neutral crate; policy and vocabulary stay on the host side.
- **Composition root**: the host or product entry point that constructs and wires these crates and
  injects their configuration.
- **Wire error body**: the shared JSON error representation (`lwy_wire::ErrorBody`) used for HTTP
  refusals, with a stable status and error code.
- **Retention budget**: the configured byte bound for a rolling local stream; the default event
  stream budget is 64 MiB before compaction.
- **Fail-open parse**: a parse that turns malformed input into an empty or default value instead
  of propagating the error. The source-scan rules flag this shape unless an explicit escape is
  justified.
- **Pinned collection size**: a test that asserts a collection has one exact large size; the scan
  flags such pins unless the count is intended behavior.
- **Source-scan**: the dev-only `lwy-source-scan` crate and its static ownership/shape gates.

## Crates

### `lwy-fs` — documents and locks

- `atomic_write` / `atomic_write_str` and streamed `atomic_write_with`: tmp-then-rename via a
  unique, exclusively created same-directory temp file, so concurrent writers each rename a
  complete version and the last rename wins; optional mode such as `0o600` set before the first
  byte (umask default otherwise); temp removed on failure.
- `split_document` / `join_document`: frontmatter fence split, body byte-preserved.
- `normalize_document`, `set_scalar`, `set_nested_scalar`, `append_to_sequence`, `ensure_key`:
  edits through `serde_yaml::Value`, unknown keys kept.
- `edit_document` with `EditOptions` and `Existing`: read, parse with the caller's format, edit,
  atomic write-back; malformed input errors and never overwrites; a no-op edit writes nothing.
- `lock::FileLock`: `open` a lock file, `acquire` an open file, or lock a `directory` itself
  without creating a path; `Mode::{Exclusive, Shared}`; `Wait::{Never, Forever, Timeout}`;
  `LockError::Contended`. Kernel advisory lock released when the holder exits or crashes.
- The only place lwy programs take a file lock: the shared Clippy config disallows
  `File::{lock, lock_shared, try_lock, try_lock_shared, unlock}` and `libc::flock` elsewhere.

### `lwy-proc` — bounded subprocesses and supervision

- `run_bounded`: feed stdin, drain stdout/stderr, timeout kills the process group, no retries;
  a stream past the default 64 MiB cap is `ProcessError::OutputExceeded`, never silently cut.
- `run_limited` with `Limits` (timeout, per-stream cap): `Overflow::Drain` keeps draining and
  reports dropped bytes in the `Outcome`; `Overflow::Terminate` ends the run; optional
  SIGTERM-to-SIGKILL grace. `ProcessError::Spawn` marks a start failure.
- `replace_process`: exec a foreground service with stdin from an anonymous file.
- The only place lwy programs run a subprocess: the shared Clippy config disallows
  `Command::{output, status, spawn}` and `CommandExt::exec` elsewhere.
- `run_supervised` is additive for cancellation, independent caps and macOS resource/group
  supervision; see [its contract and example](crates/lwy-proc/README.md).

### `lwy-diag` — local event streams

- `Event<S>`: record generic over the host's source vocabulary, opaque JSON payload;
  `EventSink<S>`, `NullSink`.
- `NdjsonSink<S>`: bounded rolling stream, `0600`, sibling advisory lock, atomic compaction,
  tail reads.
- `read_locked_snapshot`: bounded byte snapshot under the shared lock;
  `SnapshotError::Changed` when the stream length moves during the read.

### `lwy-output` — the terminal writer

`Output` is the one terminal writer every lwy program uses (the shared Clippy preset denies the
print macros): `result` (one JSON document under `Mode::Json`, else text), `line`,
`error`/`warning`/`hint`/`info` on stderr (`error: …` text, or JSON lines in JSON mode),
`prompt`, `progress` (a terminal person only), and `raw` for protocol bytes.
`Settings::for_terminal(json, stderr_is_terminal, no_color)` is host-decided; a closed pipe ends
output without a panic; `Capture` supports tests.

### `lwy-server` — routes, auth, proxy, assets, diagnostics

- `Routes` is the builder every host route goes through. Each `route`, `nest_service`, and
  `fallback` takes a `RouteClass` (`Public`, `Primary`, `PrimaryOrDevice`,
  `PrimaryOrScoped`, per method through `Access`); credentials come only from the
  `Authorization` header, never a URL.
- `into_router(auth)` adds one whole-router gate: unclassified routes are refused (`500`, fail
  closed); no recognized credential → `401`; a recognized credential the class rejects → `403`
  (all `no-store`, each body the shared error body); the admitted `Credential` is handed to the
  handler as an extension. Refusal is inside each route, so a per-group layer such as
  `RequestDiagnostics::observe` still sees it.
- `RouteTable` lets a host enumerate every route's class in a test.
- `Auth` identifies a bearer as `Credential`: absent, unrecognized, primary, paired device via
  injected `DeviceCheck`, or scoped via injected `ScopeCheck` returning `ScopeVerdict`. Bearer
  and stored primary compare constant-time after surrounding ASCII whitespace is trimmed; an
  empty token is absent. `Auth::service(ServiceToken)` reads the primary from the
  `X-Lwy-Service-Token` header (wire value `x-lwy-service-token`) for a boundary service behind
  the proxy.
- `proxy_router` classifies `PrimaryOrScoped` at/below the protected prefix and `Public`
  otherwise; longest-prefix upstream match; redirects never followed; paths URL normalization
  would change are refused. `Authorization`, `Cookie`, `Proxy-Authorization`, and hop-by-hop
  headers are never forwarded; each `Upstream`'s optional `credential` is sent as
  `SERVICE_TOKEN_HEADER`. `ServiceToken` has redacted `Debug` and constant-time `matches`.
- Assets: `spa_fallback_response`; `Asset`/`find_asset`/`asset_response` (exact-match embedded
  table, no filesystem access); `BinaryAsset`/`find_binary_asset`/`binary_asset_response` for
  byte bodies such as fonts.
- `RequestDiagnostics::observe(router, component)` emits failed responses as
  `diagnostic.request` events through `lwy-diag`: static component, status class, coalesced
  count; never path, query, headers, or body; host `lwy_time::SharedClock` and source injected.
- `ApiError` (`ApiError::new(ErrorCode, message)` plus optional `detail`, `fix`, `check`):
  every refusal is the one JSON error body `lwy_wire::ErrorBody` from lwy-design (re-exported
  with `ErrorCode`), with the status its code owns — gate, proxy, SPA fallback, and asset tables
  all answer with it.

### `lwy-http` — the outbound client

The one outbound HTTP client builder: `Client` (async) and `blocking::Client` (feature
`blocking`), each built for a named `Purpose` from a `Policy`: `remote(timeout)` (system proxy, up
to 10 redirect hops), `local(timeout)` (no proxy, redirects returned), `reverse_proxy()` (no
timeout, redirects returned), and `pinned(timeout, pem)` (feature `rustls`: https only, only
the pinned cert trusted, host name unchecked). Setters `with_proxy`, `with_redirects`,
`with_connect_timeout`, `with_user_agent`, `with_https_only`. An `EgressHook` admits each
target before `request`/`get`/`post` returns a `RequestBuilder` and again on every redirect
hop.

A refusal is `HttpError::Refused { purpose, host }` (never a path or query); `is_refused` finds
one inside a `reqwest::Error`; `describe_error` maps a `reqwest::Error` to a static category
(`timed out`, `connection failed`, `HTTP status 404`, …) instead of its URL-carrying text.
`AllowOrigins::from_endpoints` admits exactly the declared endpoints' origins (scheme, host,
effective port). The shared Clippy config disallows `reqwest::{Client, blocking::Client}::{new, builder}`, `ClientBuilder::new`, and `reqwest::{get, blocking::get}` elsewhere.

### `lwy-time` — clock and time formats

- `Clock` (`now() -> SystemTime`, `Send + Sync`; `SharedClock = Arc<dyn Clock>`),
  `SystemClock` (the one reader of `SystemTime::now`; Clippy disallows `SystemClock::new`
  outside a host `#[expect]`, as it does the `time` crate's `now_utc`/`now_local`), and
  `FixedClock` (`at_unix_seconds`, `at_unix_millis`, `set`, `advance`) for tests.
- `unix_seconds`/`unix_millis` (0 before the epoch) and `from_unix_seconds`/`from_unix_millis`.
- `CivilDate` (validated proleptic Gregorian): `from_days`/`to_days` since 1970-01-01 (Howard Hinnant's algorithms), `from_unix_seconds` (UTC), `parse`/`Display` for `YYYY-MM-DD`,
  `compact` (`YYYYMMDD`), `add_days`, `weekday` (`Weekday`, Monday- or Sunday-numbered),
  `iso_week`.
- `DateTime`: date, hour, minute, second, millisecond of an instant at a fixed `UtcOffset`.
- `MinuteOfDay` validates minute values and `HH:MM` text (`24:00` only when explicitly allowed);
  `UtcTimeWindow`, `HolidayCalendar`, and `evaluate_utc_windows` evaluate recurring UTC windows
  with optional holiday/workday exceptions and an injected timestamp.
- RFC 3339: `format_unix_seconds` (`…T15:06:54Z`), `format_unix_millis`
  (`…T15:06:54.123Z`, JavaScript `toISOString` shape), `format_rfc3339_seconds`/`_millis` for
  a `SystemTime`, `parse_rfc3339` (`T`/`t`, any fraction, `Z` or `±HH:MM`) → `UnixTime`.
- `duration::parse_secs` (`30m`, `1.5h` → seconds); `duration::format_compact` emits every
  non-zero unit days-down-to-seconds (`5s`, `3m4s`, `1h2m`, `2d3h`; truncate first for fewer
  units).
- `UtcOffset::parse`/`FromStr` (`Z`, `UTC`, `0`, or signed `H`, `HH`, `HHMM`, `H:MM`,
  `HH:MM`; unsigned = east; at most 14:00 either way), `Display` (`+08:00`), `minutes()`.
- `poll_until(step, timeout, pacer, ready)` polls until `ready` or budget spent, with a final
  check and no pause past budget. `Pacer` is `SleepBudget` (counts pauses, reads no clock) or
  `ClockPacer` (measures on injected `Clock`, so slow checks count); both sleep via a
  host-supplied pause. `TimeError` is `Malformed`/`OutOfRange`. The source-scan gate rejects
  civil-date constants and timestamp text in any other `lwy-*` crate's production code.

### `lwy-source-scan` — repository gates

The source-scan gates every repository runs, as a dev-dependency:

- `source_files(root, trees)`: every Rust file under the trees, skipping `target/`,
  `node_modules/`, and dot directories; a tree with no Rust file panics, so a gate never passes
  by scanning nothing.
- Helpers: `lines_where`/`lines_where_from` (comment lines are never hits), `covered`,
  `is_test_path`, `production_text`, `test_start`, `has_marker` (a `// lwy:<escape> <reason>`
  exemption needs its reason).
- Shapes: `pinned_collection_size` (escape `lwy:count-is-behavior`),
  `stringified_url_error` with `uses_outbound_client`, `renames_a_temp`, `hand_rolled_date`,
  `hand_rolled_constant_time_eq`, `direct_lwy_http_client`, `joins_root_runtime_literal`,
  `fail_open_parse` (a `toml`/`serde_json`/`serde_yaml` parse followed by `.ok()`,
  `.unwrap_or_default()`, `.unwrap_or(..)`, or `.unwrap_or_else(|_| ..)`; escape
  `lwy:fail-open`), and `blocking_in_async` with `BlockingScan` (host blocking prefixes/helpers;
  a call in an `async` body outside a helper call; escape `lwy:blocking-ok`).
- `tests/repository.rs` runs the workspace-wide checks for pinned sizes, URL errors, fail-open
  parses, temp renames, and date math; the other shapes are exported gate helpers covered by the
  crate's unit tests.

## Use from a product

The legacy process APIs keep their existing behavior; `run_supervised` is the additive entry for
mandatory cancellation, independent caps and macOS resource/group supervision — see
[lwy-proc's contract and example](crates/lwy-proc/README.md).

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

A product layers its vocabulary on top — e.g. `type Event = lwy_diag::Event<MySource>` with a
strict source enum (decoding then rejects unknown sources) — plus its own event types,
aggregations over `read_locked_snapshot`, and route assembly around the `lwy-server` helpers.

Observable contracts a change must keep:

- **Temp files**: `<file>.<random>.lwytmp` (unique per write, always ending `.lwytmp` so
  `*.lwytmp` matches); it replaced the fixed `<file>.lwytmp` shared by two concurrent writers.
- **Event wire shape**: `ts`, `source`, `type`, optional `name` and `data`, `private` only when
  true.
- **Stream files**: lock `<file>.lock`, compaction temp `<file>.compact.tmp`, `0600` modes,
  default 64 MiB budget.
- **Auth gate**: `500 route has no auth class`, plus `401` and `403` refusals.
- **Proxy**: 1 MiB request-body cap; `404 no upstream`, `400 invalid upstream path`,
  `502 upstream offline`.
- **`lwy-proc`**: default 64 MiB per-stream output cap.

A breaking change lands in two steps (add, migrate every product, remove).

## Gates

```sh
make check   # rustfmt check, Clippy with warnings denied, crate tests (incl. standards parity)
```

Requirements: a Rust toolchain and `libs/standards` checked out next to this repository.

## Versions

Annotated tags `v<major>.<minor>.<patch>`. Consumers record the tag in their submodule pointer.
