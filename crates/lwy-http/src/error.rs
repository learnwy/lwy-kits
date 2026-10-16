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

/// A transport failure as a static category (`timed out`, `connection failed`, `HTTP status 404`,
/// ...), for error text and logs. A `reqwest::Error` displays its URL, whose path or query may hold
/// a secret such as a webhook key or token; callers report this instead of formatting the error.
pub fn describe_error(error: &reqwest::Error) -> String {
    let category = if is_refused(error) {
        "egress refused"
    } else if error.is_timeout() {
        "timed out"
    } else if error.is_connect() {
        "connection failed"
    } else if let Some(status) = error.status() {
        return format!("HTTP status {}", status.as_u16());
    } else if error.is_redirect() {
        "redirect failed"
    } else if error.is_decode() {
        "invalid response body"
    } else if error.is_body() {
        "request or response body failed"
    } else if error.is_builder() {
        "invalid request"
    } else {
        "request failed"
    };
    category.to_string()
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
