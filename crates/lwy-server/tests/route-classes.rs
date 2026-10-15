//! Route classes as values: which credential each class admits, per-method overrides, and the
//! one-class-per-route rule.

use axum::http::Method;
use axum::routing::{get, post};
use lwy_server::{Access, Admission, Credential, RouteClass, Routes};

#[test]
fn every_class_against_every_credential() {
    let credentials = [
        Credential::Absent,
        Credential::Unrecognized,
        Credential::Primary,
        Credential::Device,
        Credential::Scoped { in_scope: true },
        Credential::Scoped { in_scope: false },
    ];
    // One letter per credential above: Allowed, Unauthorized (401), Forbidden (403).
    let rows = [
        (RouteClass::Public, "AAAAAA"),
        (RouteClass::Primary, "UUAFFF"),
        (RouteClass::PrimaryOrDevice, "UUAAFF"),
        (RouteClass::PrimaryOrScoped, "UUAFAF"),
        (RouteClass::PrimaryOrScopedQuery, "UUAFAF"),
    ];
    for (class, expected) in rows {
        for (credential, letter) in credentials.iter().zip(expected.chars()) {
            let want = match letter {
                'A' => Admission::Allowed,
                'U' => Admission::Unauthorized,
                _ => Admission::Forbidden,
            };
            assert_eq!(
                class.admits(*credential),
                want,
                "{class:?} with {credential:?}"
            );
        }
    }
}

#[test]
fn a_method_override_widens_only_that_method_and_head_follows_get() {
    let access = Access::new(RouteClass::Primary).method(Method::GET, RouteClass::PrimaryOrScoped);
    assert_eq!(access.class_for(&Method::GET), RouteClass::PrimaryOrScoped);
    assert_eq!(access.class_for(&Method::HEAD), RouteClass::PrimaryOrScoped);
    assert_eq!(access.class_for(&Method::PUT), RouteClass::Primary);
    assert_eq!(access.class_for(&Method::DELETE), RouteClass::Primary);
}

#[test]
#[should_panic(expected = "classified twice")]
fn a_path_cannot_be_classified_twice() {
    let a: Routes = Routes::new().route("/x", RouteClass::Primary, get(|| async { "" }));
    let b: Routes = Routes::new().route("/x", RouteClass::Public, post(|| async { "" }));
    let _ = a.merge(b);
}
