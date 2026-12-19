//! The egress hook: which targets a client built for a purpose may reach.

use reqwest::Url;

use crate::error::HttpError;

/// The named reason a client exists (such as `model-catalog` or `daemon-readiness`). The host owns the
/// vocabulary; the name appears in refusals so a person can tell which client was stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Purpose(&'static str);

impl Purpose {
    /// A purpose with a static name.
    pub const fn new(name: &'static str) -> Self {
        Self(name)
    }

    /// The purpose's name.
    pub const fn name(self) -> &'static str {
        self.0
    }
}

/// Admits or refuses a target before a request is built and before each redirect is followed.
pub trait EgressHook: Send + Sync {
    /// Whether a client built for `purpose` may send a request to `target`.
    fn admits(&self, purpose: Purpose, target: &Url) -> bool;
}

/// One origin: scheme, lowercase host, and the explicit or scheme-default port.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Origin {
    scheme: String,
    host: String,
    port: Option<u16>,
}

impl Origin {
    fn of(url: &Url) -> Option<Self> {
        Some(Self {
            scheme: url.scheme().to_ascii_lowercase(),
            host: url.host_str()?.to_ascii_lowercase(),
            port: url.port_or_known_default(),
        })
    }
}

/// The default hook: admit exactly the origins of the endpoints the caller declared (from its
/// configuration or a constant) and refuse every other target, including a redirect to another
/// scheme, host, or port. An empty declaration admits nothing.
#[derive(Debug, Clone, Default)]
pub struct AllowOrigins {
    origins: Vec<Origin>,
}

impl AllowOrigins {
    /// The origins of `endpoints`. An endpoint that is not an absolute URL with a host is
    /// [`HttpError::InvalidEndpoint`]; the error never echoes the endpoint, which may carry a
    /// secret in its path or query.
    pub fn from_endpoints<I, S>(endpoints: I) -> Result<Self, HttpError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut origins = Vec::new();
        for endpoint in endpoints {
            let url = Url::parse(endpoint.as_ref()).map_err(|_| HttpError::InvalidEndpoint)?;
            let origin = Origin::of(&url).ok_or(HttpError::InvalidEndpoint)?;
            if !origins.contains(&origin) {
                origins.push(origin);
            }
        }
        Ok(Self { origins })
    }
}

impl EgressHook for AllowOrigins {
    fn admits(&self, _purpose: Purpose, target: &Url) -> bool {
        Origin::of(target).is_some_and(|origin| self.origins.contains(&origin))
    }
}
