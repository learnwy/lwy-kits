//! Route authorization as a router layer over classified routes.
//!
//! A host registers every route through [`Routes`], which requires an auth class ([`Access`])
//! for each one, so the class is decided where the route is written. [`Routes::into_router`]
//! applies one layer over the whole router that looks up the class of the route axum matched and
//! admits or refuses the request before any handler runs (`gate`):
//!
//! - a route registered without a class (a raw axum route merged in) is refused with `500`:
//!   the gap is a host bug, and it fails closed;
//! - `401` when no credential the host recognizes is presented;
//! - `403` when a recognized credential (a paired device, a scoped token) is not admitted on
//!   this route (every refusal carries `Cache-Control: no-store`);
//! - otherwise the handler runs, with the [`Credential`] in the request extensions so a handler
//!   that shapes its answer by caller (a primary-only control flag) reads it there.
//!
//! The table is public ([`RouteTable`]) so a host can enumerate every route and its class in a
//! test.

use crate::auth::{Auth, Credential};
use crate::gate::{Gate, enforce, gate};
use axum::{
    Router, extract::Request, handler::Handler, http::Method, middleware, response::IntoResponse,
    routing::MethodRouter,
};
use std::collections::BTreeMap;
use std::convert::Infallible;
use std::sync::Arc;

/// Which credentials a route admits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouteClass {
    /// No credential is read: health, the app shell and its assets, pairing (which carries its
    /// own one-time code).
    Public,
    /// The primary token only.
    Primary,
    /// The primary token or a paired device's token.
    PrimaryOrDevice,
    /// The primary token, or a scoped token whose scope admits the request path.
    PrimaryOrScoped,
    /// As [`RouteClass::PrimaryOrScoped`], and a scoped token may also ride in the `token`
    /// query parameter, for clients that cannot set headers (`EventSource`). The primary token
    /// is never accepted from the query.
    PrimaryOrScopedQuery,
}

/// The outcome of checking one credential against one class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Admission {
    /// The request may proceed.
    Allowed,
    /// No recognized credential: `401`.
    Unauthorized,
    /// A recognized credential this route does not admit: `403`.
    Forbidden,
}

impl RouteClass {
    /// Whether `credential` may reach a route of this class.
    pub fn admits(self, credential: Credential) -> Admission {
        match (self, credential) {
            (Self::Public, _) | (_, Credential::Primary) => Admission::Allowed,
            (_, Credential::Absent | Credential::Unrecognized) => Admission::Unauthorized,
            (Self::PrimaryOrDevice, Credential::Device) => Admission::Allowed,
            (
                Self::PrimaryOrScoped | Self::PrimaryOrScopedQuery,
                Credential::Scoped { in_scope: true },
            ) => Admission::Allowed,
            _ => Admission::Forbidden,
        }
    }
}

/// The classes of one route: a default for every method, with optional per-method overrides
/// (a resource whose read admits more callers than its writes).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Access {
    default: RouteClass,
    methods: Vec<(Method, RouteClass)>,
}

impl Access {
    /// Every method of the route has `default`. Write the strictest class here and widen the
    /// methods that need it, so a method added later starts strict.
    pub fn new(default: RouteClass) -> Self {
        Self {
            default,
            methods: Vec::new(),
        }
    }

    /// `method` has `class` instead of the default.
    pub fn method(mut self, method: Method, class: RouteClass) -> Self {
        self.methods.retain(|(m, _)| *m != method);
        self.methods.push((method, class));
        self
    }

    /// The class of `method`; `HEAD` follows `GET` unless it has its own.
    pub fn class_for(&self, method: &Method) -> RouteClass {
        let find = |m: &Method| {
            self.methods
                .iter()
                .find(|(candidate, _)| candidate == m)
                .map(|(_, class)| *class)
        };
        find(method)
            .or_else(|| {
                (*method == Method::HEAD)
                    .then(|| find(&Method::GET))
                    .flatten()
            })
            .unwrap_or(self.default)
    }
}

impl From<RouteClass> for Access {
    fn from(class: RouteClass) -> Self {
        Self::new(class)
    }
}

/// Every classified route of a router: route templates as axum reports them in
/// [`axum::extract::MatchedPath`], nested-service prefixes, and the fallback.
#[derive(Clone, Debug, Default)]
pub struct RouteTable {
    routes: BTreeMap<String, Access>,
    nested: Vec<(String, RouteClass)>,
    fallback: Option<RouteClass>,
}

/// Where a request landed, as far as the table can tell.
pub(crate) enum Lookup {
    /// A classified route, nested service, or fallback with this class.
    Class(RouteClass),
    /// A route axum matched that has no class.
    Unclassified,
    /// No route, nested service, or fallback.
    Unrouted,
}

impl RouteTable {
    /// Every route template and its access, in template order.
    pub fn routes(&self) -> impl Iterator<Item = (&str, &Access)> {
        self.routes
            .iter()
            .map(|(path, access)| (path.as_str(), access))
    }

    /// Every nested-service prefix and the class of everything below it.
    pub fn nested(&self) -> impl Iterator<Item = (&str, RouteClass)> {
        self.nested
            .iter()
            .map(|(prefix, class)| (prefix.as_str(), *class))
    }

    /// The class of the fallback (requests no route matched), if one is registered.
    pub fn fallback(&self) -> Option<RouteClass> {
        self.fallback
    }

    fn insert(&mut self, path: &str, access: Access) {
        assert!(
            self.routes.insert(path.to_owned(), access).is_none(),
            "route `{path}` is classified twice: give one route one class"
        );
    }

    fn merge(&mut self, other: RouteTable) {
        for (path, access) in other.routes {
            self.insert(&path, access);
        }
        self.nested.extend(other.nested);
        if let Some(class) = other.fallback {
            assert!(self.fallback.is_none(), "two fallbacks cannot be merged");
            self.fallback = Some(class);
        }
    }

    /// A request with a matched template takes that template's class, or is unclassified. A
    /// request without one reached either a nested service below a prefix or the fallback.
    pub(crate) fn lookup(&self, matched: Option<&str>, path: &str, method: &Method) -> Lookup {
        if let Some(template) = matched {
            return match self.routes.get(template) {
                Some(access) => Lookup::Class(access.class_for(method)),
                None => Lookup::Unclassified,
            };
        }
        let nested = self
            .nested
            .iter()
            .filter(|(prefix, _)| {
                let prefix = prefix.trim_end_matches('/');
                path == prefix || path.starts_with(&format!("{prefix}/"))
            })
            .max_by_key(|(prefix, _)| prefix.len());
        match (nested, self.fallback) {
            (Some((_, class)), _) => Lookup::Class(*class),
            (None, Some(class)) => Lookup::Class(class),
            (None, None) => Lookup::Unrouted,
        }
    }
}

/// An axum router whose every route carries an auth class. Build with [`Routes::route`],
/// [`Routes::nest_service`], [`Routes::fallback`], and [`Routes::merge`]; finish with
/// [`Routes::into_router`].
pub struct Routes<S = ()> {
    router: Router<S>,
    table: RouteTable,
}

impl<S> Default for Routes<S>
where
    S: Clone + Send + Sync + 'static,
{
    fn default() -> Self {
        Self::new()
    }
}

impl<S> Routes<S>
where
    S: Clone + Send + Sync + 'static,
{
    /// No routes.
    pub fn new() -> Self {
        Self {
            router: Router::new(),
            table: RouteTable::default(),
        }
    }

    /// Register `method_router` at `path` with `access`. Panics when `path` already has a class:
    /// put every method of a path in one call and use [`Access::method`] for differences.
    pub fn route(
        mut self,
        path: &str,
        access: impl Into<Access>,
        method_router: MethodRouter<S>,
    ) -> Self {
        self.table.insert(path, access.into());
        self.router = self
            .router
            .route(path, method_router.layer(middleware::from_fn(enforce)));
        self
    }

    /// Mount `service` at `path` and everything below it, all with `class`.
    pub fn nest_service<T>(mut self, path: &str, class: RouteClass, service: T) -> Self
    where
        T: tower::Service<Request, Error = Infallible> + Clone + Send + Sync + 'static,
        T::Response: IntoResponse,
        T::Future: Send + 'static,
    {
        let prefix = path.trim_end_matches('/');
        self.table.insert(prefix, class.into());
        self.table.insert(&format!("{prefix}/"), class.into());
        self.table.nested.push((prefix.to_owned(), class));
        let enforced = tower::Layer::layer(&middleware::from_fn(enforce), service);
        self.router = self.router.nest_service(path, enforced);
        self
    }

    /// The handler for requests no route matches, with `class`.
    pub fn fallback<H, T>(mut self, class: RouteClass, handler: H) -> Self
    where
        H: Handler<T, S>,
        T: 'static,
    {
        assert!(self.table.fallback.is_none(), "the fallback is set twice");
        self.table.fallback = Some(class);
        self.router = self
            .router
            .fallback(handler.layer(middleware::from_fn(enforce)));
        self
    }

    /// Merge another set of classified routes. Panics on a path classified in both.
    pub fn merge(mut self, other: Routes<S>) -> Self {
        self.table.merge(other.table);
        self.router = self.router.merge(other.router);
        self
    }

    /// Provide the state, as [`Router::with_state`].
    pub fn with_state<S2>(self, state: S) -> Routes<S2> {
        Routes {
            router: self.router.with_state(state),
            table: self.table,
        }
    }

    /// Transform the underlying router, for layers that observe or limit requests. A route
    /// added inside `f` has no class, and the auth layer refuses it.
    pub fn map_router(mut self, f: impl FnOnce(Router<S>) -> Router<S>) -> Self {
        self.router = f(self.router);
        self
    }

    /// The classified routes.
    pub fn table(&self) -> &RouteTable {
        &self.table
    }

    /// The router with the auth gate over every route, admitting with `auth`. Merge nothing
    /// into the result: a route merged after this point is outside the gate (a classified one
    /// then fails closed in its enforcement step; an unclassified one is unguarded).
    pub fn into_router(self, auth: Arc<Auth>) -> Router<S> {
        let state = Gate {
            table: Arc::new(self.table),
            auth,
        };
        self.router
            .layer(middleware::from_fn_with_state(state, gate))
    }
}
