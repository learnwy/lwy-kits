//! The two halves of route authorization.
//!
//! The **gate** is one layer over the whole host router ([`crate::Routes::into_router`]). It
//! looks up the class of the route axum matched, refuses an unclassified route (`500`, a host
//! bug that fails closed) or an unrouted request (`404`) itself, and otherwise decides admission
//! from the bearer and records that decision in the request.
//!
//! The **enforcement** step sits on every classified route, innermost, attached by `Routes` when
//! the route is registered. It turns a refusal into the `401`/`403` response, or hands the
//! admitted [`Credential`] to the handler. Being inside any layer a host adds per feature (such
//! as request diagnostics), a refusal is observed under that feature like any other failure.
//! Without a decision (a classified route served without the gate) it fails closed with `500`.

use crate::auth::{Auth, Credential};
use crate::error::{ApiError, uncacheable};
use crate::routes::{Admission, Lookup, RouteClass, RouteTable};
use axum::{
    extract::{MatchedPath, Request, State},
    middleware::Next,
    response::Response,
};
use lwy_wire::ErrorCode;
use std::sync::Arc;

/// The gate's shared state: the host's route table and its bearer verifiers.
#[derive(Clone)]
pub(crate) struct Gate {
    pub(crate) table: Arc<RouteTable>,
    pub(crate) auth: Arc<Auth>,
}

/// What the gate decided for one request, read by the enforcement step.
#[derive(Clone, Copy)]
enum Decision {
    /// Proceed; `None` on a public route, where no credential is read.
    Admit(Option<Credential>),
    /// Refuse with this code (and its status) and static reason.
    Refuse(ErrorCode, &'static str),
}

/// The gate middleware (see the module documentation).
pub(crate) async fn gate(State(gate): State<Gate>, mut request: Request, next: Next) -> Response {
    let matched = request
        .extensions()
        .get::<MatchedPath>()
        .map(|m| m.as_str().to_owned());
    let lookup = gate
        .table
        .lookup(matched.as_deref(), request.uri().path(), request.method());
    let decision = match lookup {
        Lookup::Unclassified => {
            return refuse(ErrorCode::Internal, "route has no auth class");
        }
        Lookup::Unrouted => return refuse(ErrorCode::NotFound, "not found"),
        Lookup::Class(RouteClass::Public) => Decision::Admit(None),
        Lookup::Class(class) => decide(&gate.auth, class, &request),
    };
    request.extensions_mut().insert(decision);
    next.run(request).await
}

/// Admission for a non-public class: the header credential, and for the query class also a
/// scoped token from `?token=`. The first admitted credential wins; otherwise a recognized but
/// unadmitted credential is `403`, anything else `401`.
fn decide(auth: &Auth, class: RouteClass, request: &Request) -> Decision {
    let path = request.uri().path();
    let mut candidates = vec![auth.credential(request.headers(), path)];
    if class == RouteClass::PrimaryOrScopedQuery
        && let Some(token) = query_token(request.uri().query())
    {
        // Only a scoped token may ride in a URL; anything else there counts as unrecognized.
        candidates.push(match auth.credential_of(token, path) {
            scoped @ Credential::Scoped { .. } => scoped,
            _ => Credential::Unrecognized,
        });
    }
    if let Some(credential) = candidates
        .iter()
        .find(|c| class.admits(**c) == Admission::Allowed)
    {
        return Decision::Admit(Some(*credential));
    }
    if candidates
        .iter()
        .any(|c| class.admits(*c) == Admission::Forbidden)
    {
        Decision::Refuse(
            ErrorCode::Forbidden,
            "this credential may not reach this route",
        )
    } else {
        Decision::Refuse(ErrorCode::Unauthorized, "missing or invalid bearer token")
    }
}

/// The enforcement middleware (see the module documentation).
pub(crate) async fn enforce(mut request: Request, next: Next) -> Response {
    match request.extensions_mut().remove::<Decision>() {
        Some(Decision::Admit(credential)) => {
            if let Some(credential) = credential {
                request.extensions_mut().insert(credential);
            }
            next.run(request).await
        }
        Some(Decision::Refuse(code, reason)) => refuse(code, reason),
        None => refuse(ErrorCode::Internal, "route served without the auth layer"),
    }
}

/// A refusal (the shared error body) that no cache keeps.
fn refuse(code: ErrorCode, reason: &'static str) -> Response {
    uncacheable(ApiError::new(code, reason))
}

/// The raw value of the `token` query parameter. Tokens are hex, so no percent-decoding is
/// done: an encoded token simply does not match.
fn query_token(query: Option<&str>) -> Option<&str> {
    query?
        .split('&')
        .find_map(|pair| pair.strip_prefix("token="))
        .filter(|token| !token.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_token_reads_only_the_token_parameter() {
        assert_eq!(query_token(Some("a=1&token=abc")), Some("abc"));
        assert_eq!(query_token(Some("token=")), None);
        assert_eq!(query_token(Some("xtoken=abc")), None);
        assert_eq!(query_token(None), None);
    }
}
