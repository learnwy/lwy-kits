# Changelog

## Unreleased

- feat(rust): `clippy.toml` disallows building reqwest clients directly
  (`reqwest::{Client, blocking::Client}::{new, builder}`, `ClientBuilder::new`,
  `reqwest::{get, blocking::get}`, all `allow-invalid`); outbound clients come from lwy-http

## v0.3.2 — 2026-10-11

lockfiles on the public registry, with a lockfile check

- build(standards): lockfiles on the public registry, with a check (6a09a52)

## v0.3.1 — 2026-10-11

the gate workflow fetches npm tarballs from the public registry

- fix(ci): fetch npm tarballs from the public registry on the runner (0c39afd)

## v0.3.0 — 2026-10-11

gate workflow template; commit-message check documented

- ci(standards): a gate workflow template, adopted by lwy-standards (9f84c32)
- docs(git): describe the inline commit-message check (8cc3a5a)

## v0.2.0 — 2026-10-11

One release script for every lwy library

- fix(release): the trailer is its own paragraph so git parses it (06aea07)
- feat(release): one release script for every lwy library (c805b26)
