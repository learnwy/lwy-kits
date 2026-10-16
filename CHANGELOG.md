# Changelog

## v0.6.0 — 2026-10-16

lwy-output, bounded lwy-proc, lwy-http with URL-free errors, lwy-time, streamed atomic writes, route classes and ApiError

- docs(changelog): notes for v0.6.0 (dee977b)
- test: neutral examples instead of a product route (68951b9)
- feat(http,fs): URL-free error text and streamed atomic writes (978d1f4)
- docs: match the code after the foundations work (addeaae)
- feat: lwy-http (policies + egress hook) and lwy-time (one clock, civil dates, RFC 3339) (faf246f)
- feat(server): ApiError renders the shared ErrorBody for every refusal (4dd241c)
- feat: bounded output in lwy-proc; route auth classes in lwy-server (e5fc294)
- refactor: split lwy-diag's sink; adopt clippy.toml and the line gate (603d51d)
- feat(lwy-output): the one terminal writer for lwy programs (36f0eb4)
- chore: license under GPL-3.0-only (38c6651)
- fix(lwy-server): trim whitespace around the bearer and the stored token (3f060a2)
- docs(agents): trailer names the agent, its model, and the address (6eaf10f)
- fix(server): proxy a prefix's trailing-slash form too (a4c7a71)
- feat(server): admit scoped tokens on the paths their scope allows (346a8f5)

### v0.6.0 notes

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

Recorded from the commits since v0.5.0:

- feat(server): `ApiError` renders the shared `ErrorBody` for every refusal (4dd241c)
- feat: bounded output in lwy-proc (per-stream cap); route auth classes in lwy-server (e5fc294)
- feat(lwy-output): the one terminal writer for lwy programs (36f0eb4)
- refactor: lwy-diag's sink split; adopt `clippy.toml` and the 400-line gate (603d51d)
- feat(server): admit scoped tokens on the paths their scope allows (346a8f5)
- fix(server): proxy a prefix's trailing-slash form too (a4c7a71); trim whitespace around the
  bearer and the stored token (3f060a2)
- chore: license under GPL-3.0-only (38c6651)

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
