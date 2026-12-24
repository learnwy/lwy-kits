use super::*;

#[test]
fn codes_round_trip_and_own_one_status_each() {
    let mut statuses = std::collections::BTreeSet::new();
    for code in ErrorCode::ALL {
        let wire = serde_json::to_value(code).unwrap();
        assert_eq!(wire, code.as_str());
        assert_eq!(serde_json::from_value::<ErrorCode>(wire).unwrap(), code);
        assert!(statuses.insert(code.status()), "{code:?} shares a status");
        assert_eq!(ErrorCode::for_status(code.status()), code);
    }
    assert_eq!(ErrorCode::for_status(429), ErrorCode::RateLimited);
    assert_eq!(ErrorCode::for_status(418), ErrorCode::BadRequest);
    assert_eq!(ErrorCode::for_status(507), ErrorCode::Internal);
}

#[test]
fn check_slug_validator_accepts_machine_slugs_and_rejects_prose() {
    assert!(ErrorBody::is_valid_check_slug("if-match"));
    assert!(ErrorBody::is_valid_check_slug("service-auth"));
    assert!(ErrorBody::is_valid_check_slug("lore_validation"));
    assert!(!ErrorBody::is_valid_check_slug(""));
    assert!(!ErrorBody::is_valid_check_slug(
        "name a project from GET /api"
    ));
    assert!(!ErrorBody::is_valid_check_slug("UpperCase"));
}

#[test]
fn the_body_omits_absent_specifics_and_round_trips() {
    let body = ErrorBody::new(ErrorCode::NotFound, "unknown extension");
    assert_eq!(
        serde_json::to_string(&body).unwrap(),
        r#"{"code":"not_found","message":"unknown extension"}"#
    );
    let full = body.with_detail("x").with_fix("y").with_check("slug");
    let text = serde_json::to_string(&full).unwrap();
    assert_eq!(serde_json::from_str::<ErrorBody>(&text).unwrap(), full);
}
