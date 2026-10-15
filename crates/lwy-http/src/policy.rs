//! Named client policies: timeouts, proxy mode, redirects, user agent, TLS trust.

use std::time::Duration;

/// How many redirect hops [`Policy::remote`] follows (reqwest's own default).
pub const DEFAULT_REDIRECT_LIMIT: usize = 10;

/// Whether the client honours the system proxy configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Proxy {
    /// Use the proxy the environment configures (reqwest's default behaviour).
    System,
    /// Connect directly, ignoring any configured proxy.
    None,
}

/// What the client does with a redirect response.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Redirects {
    /// Never follow: the redirect response is returned to the caller.
    None,
    /// Follow up to this many hops; the egress hook admits every hop, so a followed redirect
    /// stays within the admitted set (a refused hop is an error).
    Limited(usize),
}

/// A client policy. Start from a named constructor and adjust with the `with_*` methods.
#[derive(Debug, Clone)]
pub struct Policy {
    pub(crate) timeout: Option<Duration>,
    pub(crate) connect_timeout: Option<Duration>,
    pub(crate) proxy: Proxy,
    pub(crate) redirects: Redirects,
    pub(crate) user_agent: Option<String>,
    pub(crate) https_only: bool,
    #[cfg(feature = "rustls")]
    pub(crate) pinned_root: Option<Vec<u8>>,
}

impl Policy {
    fn base(timeout: Option<Duration>, proxy: Proxy, redirects: Redirects) -> Self {
        Self {
            timeout,
            connect_timeout: None,
            proxy,
            redirects,
            user_agent: None,
            https_only: false,
            #[cfg(feature = "rustls")]
            pinned_root: None,
        }
    }

    /// A remote service: the whole request bounded by `timeout`, the system proxy, and up to
    /// [`DEFAULT_REDIRECT_LIMIT`] admitted redirect hops.
    pub fn remote(timeout: Duration) -> Self {
        Self::base(
            Some(timeout),
            Proxy::System,
            Redirects::Limited(DEFAULT_REDIRECT_LIMIT),
        )
    }

    /// A service on this machine: bounded by `timeout`, no proxy, redirects returned unfollowed.
    pub fn local(timeout: Duration) -> Self {
        Self::base(Some(timeout), Proxy::None, Redirects::None)
    }

    /// A reverse proxy's upstream client: no client-side timeout (the upstream's own lifecycle
    /// bounds a response), the system proxy, and redirects returned to the downstream client.
    pub fn reverse_proxy() -> Self {
        Self::base(None, Proxy::System, Redirects::None)
    }

    /// A peer that presents a self-signed certificate the caller pinned (PEM): https only, no
    /// proxy, no redirects, and only `root_pem` trusted (the built-in roots are not). The host
    /// name is not checked, because the pinned leaf may outlive an address change; with only that
    /// certificate trusted, an unrelated certificate is still refused.
    #[cfg(feature = "rustls")]
    pub fn pinned(timeout: Duration, root_pem: impl Into<Vec<u8>>) -> Self {
        let mut policy = Self::base(Some(timeout), Proxy::None, Redirects::None);
        policy.https_only = true;
        policy.pinned_root = Some(root_pem.into());
        policy
    }

    /// Replace the proxy mode.
    pub fn with_proxy(mut self, proxy: Proxy) -> Self {
        self.proxy = proxy;
        self
    }

    /// Replace the redirect handling.
    pub fn with_redirects(mut self, redirects: Redirects) -> Self {
        self.redirects = redirects;
        self
    }

    /// Bound the connection phase separately from the whole request.
    pub fn with_connect_timeout(mut self, timeout: Duration) -> Self {
        self.connect_timeout = Some(timeout);
        self
    }

    /// Send this `User-Agent` header (none by default).
    pub fn with_user_agent(mut self, user_agent: impl Into<String>) -> Self {
        self.user_agent = Some(user_agent.into());
        self
    }

    /// Refuse plain-HTTP targets.
    pub fn with_https_only(mut self) -> Self {
        self.https_only = true;
        self
    }
}

/// Apply a [`Policy`] to a reqwest async or blocking `ClientBuilder` (they share method names).
macro_rules! configure_builder {
    ($builder:expr, $policy:expr, $redirect:expr) => {{
        let policy: &$crate::policy::Policy = $policy;
        let mut builder = $builder.redirect($redirect).https_only(policy.https_only);
        if let Some(timeout) = policy.timeout {
            builder = builder.timeout(timeout);
        }
        if let Some(timeout) = policy.connect_timeout {
            builder = builder.connect_timeout(timeout);
        }
        if policy.proxy == $crate::policy::Proxy::None {
            builder = builder.no_proxy();
        }
        if let Some(agent) = &policy.user_agent {
            builder = builder.user_agent(agent.as_str());
        }
        #[cfg(feature = "rustls")]
        if let Some(pem) = &policy.pinned_root {
            let cert = reqwest::Certificate::from_pem(pem)
                .map_err(|_| $crate::error::HttpError::InvalidCertificate)?;
            builder = builder
                .tls_built_in_root_certs(false)
                .add_root_certificate(cert)
                .danger_accept_invalid_hostnames(true);
        }
        builder
    }};
}
pub(crate) use configure_builder;
