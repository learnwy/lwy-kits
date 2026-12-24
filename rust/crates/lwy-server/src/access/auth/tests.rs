use super::*;

fn headers(value: &str) -> HeaderMap {
    let mut h = HeaderMap::new();
    h.insert("authorization", value.parse().unwrap());
    h
}

#[test]
fn primary_is_recognized_and_others_are_not() {
    let auth = Auth::new("secret");
    assert_eq!(auth.credential(&HeaderMap::new(), "/x"), Credential::Absent);
    assert_eq!(
        auth.credential(&headers("Bearer secret"), "/x"),
        Credential::Primary
    );
    assert_eq!(
        auth.credential(&headers("Bearer wrong"), "/x"),
        Credential::Unrecognized
    );
    assert_eq!(
        auth.credential(&headers("Basic secret"), "/x"),
        Credential::Absent
    );
}

#[test]
fn surrounding_whitespace_is_trimmed_on_both_sides() {
    // A pasted token often carries a trailing newline or spaces; a token file ends in `\n`.
    // An HTTP header value cannot carry CR or LF (the parser rejects or strips them), so the
    // header cases use spaces and tabs; the stored side covers the newline.
    let auth = Auth::new("secret\n");
    for value in ["Bearer secret  ", "Bearer \tsecret\t", "Bearer   secret"] {
        assert_eq!(
            auth.credential(&headers(value), "/x"),
            Credential::Primary,
            "`{value}` is accepted"
        );
    }
    assert_eq!(
        auth.credential(&headers("Bearer other  "), "/x"),
        Credential::Unrecognized
    );
    assert_eq!(
        auth.credential(&headers("Bearer  \t "), "/x"),
        Credential::Absent,
        "whitespace only is absent"
    );
}

#[test]
fn empty_primary_never_matches() {
    // Otherwise a request without an Authorization header would pass by mistake.
    let auth = Auth::new(" \n");
    assert_eq!(auth.credential(&HeaderMap::new(), "/x"), Credential::Absent);
    assert_eq!(
        auth.credential(&headers("Bearer "), "/x"),
        Credential::Absent
    );
}

#[test]
fn scoped_and_device_tokens_are_told_apart() {
    let auth = Auth::new("primary")
        .with_scope_check(Arc::new(|token: &str, path: &str| match token {
            "ext-tok" if path.starts_with("/api/reports") => ScopeVerdict::Within,
            "ext-tok" => ScopeVerdict::Outside,
            _ => ScopeVerdict::Unknown,
        }))
        .with_device_check(Arc::new(|t: &str| t == "dev-tok"));
    assert_eq!(
        auth.credential_of("ext-tok", "/api/reports/latest"),
        Credential::Scoped { in_scope: true }
    );
    assert_eq!(
        auth.credential_of("ext-tok", "/api/entities"),
        Credential::Scoped { in_scope: false }
    );
    assert_eq!(auth.credential_of("dev-tok", "/x"), Credential::Device);
    assert_eq!(auth.credential_of("primary", "/x"), Credential::Primary);
    assert_eq!(auth.credential_of("nope", "/x"), Credential::Unrecognized);
    // Without the verifiers the same tokens are unrecognized.
    let plain = Auth::new("primary");
    assert_eq!(
        plain.credential_of("ext-tok", "/api/reports/latest"),
        Credential::Unrecognized
    );
    assert_eq!(
        plain.credential_of("dev-tok", "/x"),
        Credential::Unrecognized
    );
}

#[test]
fn service_auth_reads_only_the_service_header() {
    let auth = Auth::service(ServiceToken::new("svc").unwrap());
    let mut relayed = HeaderMap::new();
    relayed.insert(SERVICE_TOKEN_HEADER, "svc".parse().unwrap());
    assert_eq!(auth.credential(&relayed, "/x"), Credential::Primary);
    // The same value as a bearer is not the service credential.
    assert_eq!(
        auth.credential(&headers("Bearer svc"), "/x"),
        Credential::Absent
    );
    let mut wrong = HeaderMap::new();
    wrong.insert(SERVICE_TOKEN_HEADER, "other".parse().unwrap());
    assert_eq!(auth.credential(&wrong, "/x"), Credential::Unrecognized);
}

#[test]
fn device_revocation_takes_effect_on_the_next_request() {
    let paired = Arc::new(std::sync::Mutex::new(vec!["dev-tok".to_string()]));
    let p2 = paired.clone();
    let auth = Auth::new("primary").with_device_check(Arc::new(move |t: &str| {
        p2.lock().unwrap().iter().any(|d| d == t)
    }));
    assert_eq!(auth.credential_of("dev-tok", "/x"), Credential::Device);
    paired.lock().unwrap().clear();
    assert_eq!(
        auth.credential_of("dev-tok", "/x"),
        Credential::Unrecognized
    );
}
