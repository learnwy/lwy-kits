//! The blocking client (feature `blocking`).

use std::sync::Arc;

use reqwest::Method;
pub use reqwest::blocking::{RequestBuilder, Response};

use crate::egress::{EgressHook, Purpose};
use crate::error::HttpError;
use crate::gate::Gate;
use crate::policy::{Policy, configure_builder};

/// A blocking HTTP client built for one purpose. Every request it builds is admitted by the
/// egress hook first; redirects follow the policy and are admitted hop by hop.
#[derive(Clone)]
pub struct Client {
    inner: reqwest::blocking::Client,
    gate: Gate,
}

impl Client {
    /// Build a client for `purpose` with `policy`, admitting targets through `hook`.
    pub fn new(
        purpose: Purpose,
        policy: &Policy,
        hook: Arc<dyn EgressHook>,
    ) -> Result<Self, HttpError> {
        let gate = Gate::new(purpose, hook);
        #[expect(
            clippy::disallowed_methods,
            reason = "lwy-http is the one place an outbound client is built"
        )]
        let builder = reqwest::blocking::Client::builder();
        let builder = configure_builder!(builder, policy, gate.redirect_policy(policy.redirects));
        let inner = builder.build().map_err(HttpError::Build)?;
        Ok(Self { inner, gate })
    }

    /// The purpose this client was built for.
    pub fn purpose(&self) -> Purpose {
        self.gate.purpose()
    }

    /// A request to `url` once the hook admits it.
    pub fn request(
        &self,
        method: Method,
        url: impl AsRef<str>,
    ) -> Result<RequestBuilder, HttpError> {
        let url = self.gate.admit(url.as_ref())?;
        Ok(self.inner.request(method, url))
    }

    /// A `GET` request to `url` once the hook admits it.
    pub fn get(&self, url: impl AsRef<str>) -> Result<RequestBuilder, HttpError> {
        self.request(Method::GET, url)
    }

    /// A `POST` request to `url` once the hook admits it.
    pub fn post(&self, url: impl AsRef<str>) -> Result<RequestBuilder, HttpError> {
        self.request(Method::POST, url)
    }
}
