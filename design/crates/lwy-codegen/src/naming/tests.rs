use super::*;

#[test]
fn camel_case_from_every_wire_spelling() {
    assert_eq!(camel("store.changed"), "storeChanged");
    assert_eq!(camel("bad_request"), "badRequest");
    assert_eq!(camel("can_control"), "canControl");
    assert_eq!(camel("menu-bar"), "menuBar");
    assert_eq!(camel("expiresIn"), "expiresIn");
    assert_eq!(camel("Manage"), "manage");
    assert_eq!(swift_ident("default"), "`default`");
    assert_eq!(swift_ident("code"), "code");
    assert_eq!(lower_first("ErrorCode"), "errorCode");
    assert_eq!(case_type("Schedule", "daily"), "ScheduleDaily");
    assert_eq!(case_type("Findings", "not-read"), "FindingsNotRead");
    assert_eq!(ts_string("it's"), "'it\\'s'");
    assert_eq!(swift_string("a\"b"), "\"a\\\"b\"");
}
