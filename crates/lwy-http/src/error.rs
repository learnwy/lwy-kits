//! Typed failures of building a client or admitting a target.

/// Why a client could not be built or a request could not be admitted. No variant carries a URL
/// path or query: those may hold secrets such as a webhook key.
#[derive(Debug, thiserror::Error)]
pub enum HttpError {
    /// The egress hook refused the target (before the request, or on a redirect).
    #[error("egress refused: {purpose} may not reach {host}")]
    Refused {
        /// The client's purpose name.
        purpose: &'static str,
        /// The refused target's host (no path or query).
        host: String,
    },
    /// The request URL is not an absolute URL.
    #[error("invalid request URL")]
    InvalidUrl,
    /// A declared endpoint is not an absolute URL with a host.
    #[error("invalid endpoint URL")]
    InvalidEndpoint,
    /// The pinned root certificate is not valid PEM.
    #[error("invalid pinned certificate")]
    InvalidCertificate,
    /// The underlying client could not be built.
    #[error("cannot build HTTP client: {0}")]
    Build(#[source] reqwest::Error),
}

/// Whether `error` (or a cause of it) is an egress refusal, such as a redirect the hook refused.
pub fn is_refused(error: &(dyn std::error::Error + 'static)) -> bool {
    let mut current = Some(error);
    while let Some(err) = current {
        if matches!(
            err.downcast_ref::<HttpError>(),
            Some(HttpError::Refused { .. })
        ) {
            return true;
        }
        current = err.source();
    }
    false
}
