//! Axum shell helpers with no product knowledge: the host assembles routes and passes tokens,
//! upstream tables, prefixes, and assets in.
//!
//! - `auth`   -- who a bearer is: primary, paired device, or scoped token (`Auth`, `Credential`)
//! - `routes` -- every route registered with an auth class (`Routes`, `RouteClass`,
//!   `Admission`) and one layer that enforces the classes, failing closed on an unclassified
//!   route
//! - `assets` -- exact-match lookup and serving of an embedded asset table
//! - `spa`    -- the single-page-app fallback response
//! - `proxy`  -- a reverse proxy that picks the longest matching path prefix, never follows
//!   upstream redirects, refuses paths that URL normalization would change, never forwards the
//!   caller's credentials or hop-by-hop headers, and presents each upstream's service token
//! - `service_token` -- the proxy-to-service credential (`ServiceToken`, `SERVICE_TOKEN_HEADER`),
//!   checked by a service with `Auth::service`
//! - `diagnostics` -- failed responses as coalesced `lwy-diag` events with no request content
//! - `error`  -- `ApiError`: every refusal as the shared wire body (`lwy_wire::ErrorBody`, JSON,
//!   the status its code owns); this crate's own refusals (auth, proxy, SPA, assets) use it

#![deny(missing_docs)]

mod access;
mod assets;
mod diagnostics;
mod error;
mod proxy;
mod routes;
mod spa;

pub use access::auth::{Auth, Credential, DeviceCheck, ScopeCheck, ScopeVerdict};
pub use access::service_token::{SERVICE_TOKEN_HEADER, ServiceToken, constant_time_eq};
pub use assets::{
    Asset, BinaryAsset, asset_response, binary_asset_response, find_asset, find_binary_asset,
};
pub use diagnostics::{REQUEST_DIAGNOSTIC_EVENT, RequestDiagnostics, StatusClass, catch_panics};
pub use error::ApiError;
pub use lwy_wire::{ErrorBody, ErrorCode};
pub use proxy::hygiene::{
    connection_nominated_headers, filter_request_headers, filter_response_headers,
    join_upstream_url,
};
pub use proxy::{Upstream, proxy_router};
pub use routes::{Access, Admission, RouteClass, RouteTable, Routes};
pub use spa::spa_fallback_response;
