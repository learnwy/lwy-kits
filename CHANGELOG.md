# Changelog

## Unreleased

- feat(lwy-http): the one outbound HTTP client builder — named policies (timeouts, proxy mode,
  redirects, user agent, https-only, pinned root), async and blocking clients, and an egress
  hook checked before each request and on every redirect hop; `AllowOrigins` default hook
- refactor(lwy-server): the proxy's upstream client is an lwy-http client (`reverse_proxy`
  policy, the upstream table's origins admitted); status codes and bodies unchanged
- feat(lwy-time): time values and formats with no product knowledge — the `Clock` trait
  (`SystemClock`, the one reader of `SystemTime::now`; `FixedClock` for tests), `CivilDate` ⇄
  days since the epoch (Hinnant's algorithms), `YYYY-MM-DD` / `YYYYMMDD`, weekdays and ISO
  weeks, `DateTime` at a fixed `UtcOffset`, RFC 3339 formatting (seconds, milliseconds) and
  parsing (any offset and fraction), and `duration::parse_secs` (moved from lwy's `lwy-types`)
- feat(lwy-server)!: `RequestDiagnostics::new` takes the host's `lwy_time::SharedClock`;
  `lwy_server::Clock` (`Arc<dyn Fn() -> u64>`) is removed
- build(standards): the shared Clippy configuration disallows `lwy_time::SystemClock::new` and
  the `time` crate's `OffsetDateTime::{now_utc, now_local}` and `UtcDateTime::now` outside a
  host's `#[expect]`

## v0.5.0 — 2026-10-11

lwy-server request diagnostics through lwy-diag

- fix(lwy-server): write request diagnostics on the blocking pool (31f9663)
- feat(lwy-server): RequestDiagnostics records failed responses through lwy-diag (71b52d0)

## v0.4.0 — 2026-10-11

lwy-fs edit_document for user-owned documents

- feat(lwy-fs): edit_document keeps a user's file safe across an edit (63a3ffd)

## v0.3.1 — 2026-10-11

Every kit crate denies missing docs

- build(crates): deny(missing_docs) in every kit crate (3574ae0)
