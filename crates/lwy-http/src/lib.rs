//! lwy-http: the one outbound HTTP client builder.
//!
//! Every outbound HTTP client of an lwy program is built here, for a named [`Purpose`], from a
//! [`Policy`] (timeouts, proxy mode, redirect handling, user agent, https-only, an optional pinned
//! root certificate) and an [`EgressHook`]. The hook admits or refuses each target: the
//! [`blocking::Client`] and [`Client`] check it before every request they build, and the redirect
//! policy checks it again on every redirect hop, so a followed redirect never leaves the admitted
//! set. A refusal is the typed [`HttpError::Refused`]; [`is_refused`] recognizes one that surfaced
//! through a redirect inside a `reqwest::Error`. A transport failure is reported through
//! [`describe_error`], a static category, never the `reqwest::Error`'s own text, which carries the
//! request URL.
//!
//! The crate knows no product: the host chooses the purposes, the policies, and the hook
//! ([`AllowOrigins`] admits exactly the origins of the endpoints the caller declared). The shared
//! Clippy preset disallows `reqwest::Client::builder`/`new`, the blocking equivalents, and
//! `reqwest::get`, so a client cannot bypass this crate.
//!
//! Features: `blocking` adds [`blocking::Client`]; `rustls` enables TLS and [`Policy::pinned`].
#![deny(missing_docs)]

#[cfg(feature = "blocking")]
pub mod blocking;
mod egress;
mod error;
mod gate;
mod nonblocking;
mod policy;

pub use egress::{AllowOrigins, EgressHook, Purpose};
pub use error::{HttpError, describe_error, is_refused};
pub use nonblocking::Client;
pub use policy::{DEFAULT_REDIRECT_LIMIT, Policy, Proxy, Redirects};
pub use reqwest::{Method, RequestBuilder, Response, StatusCode, Url};

#[cfg(test)]
mod tests;
