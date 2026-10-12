//! Axum shell helpers with no product knowledge: the host assembles routes and passes tokens,
//! upstream tables, prefixes, and assets in.
//!
//! - `auth`   -- primary/paired bearer verification (`Auth`, `check_*`)
//! - `assets` -- exact-match lookup and serving of an embedded asset table
//! - `spa`    -- the single-page-app fallback response
//! - `proxy`  -- a reverse proxy that picks the longest matching path prefix, never follows
//!   upstream redirects, and refuses paths that URL normalization would change
//! - `diagnostics` -- failed responses as coalesced `lwy-diag` events with no request content

#![deny(missing_docs)]

mod assets;
mod auth;
mod diagnostics;
mod proxy;
mod spa;

pub use assets::{
    Asset, BinaryAsset, asset_response, binary_asset_response, find_asset, find_binary_asset,
};
pub use auth::{
    Auth, DeviceCheck, ScopeCheck, check_bearer, check_paired_or_primary_bearer,
    check_primary_bearer, check_scoped_or_primary_bearer,
};
pub use diagnostics::{Clock, REQUEST_DIAGNOSTIC_EVENT, RequestDiagnostics, StatusClass};
pub use proxy::{Upstream, proxy_router};
pub use spa::spa_fallback_response;
