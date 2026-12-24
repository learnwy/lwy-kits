use super::*;
use crate::lines_where;

#[test]
fn dates_fire_on_hand_rolled_math_and_text_only() {
    assert!(hand_rolled_date("let z = days + 719_468;"));
    assert!(hand_rolled_date("format!(\"{y:04}-{m:02}-{d:02}\")"));
    assert!(!hand_rolled_date("format!(\"{:02}:{:02}\", h, m)"));
}

#[test]
fn temp_renames_fire_and_moves_pass() {
    assert!(renames_a_temp("std::fs::rename(&tmp_out, out_path)?;"));
    assert!(renames_a_temp(
        ".and_then(|()| std::fs::rename(&registry_tmp, cache.join(\"registry.json\")))"
    ));
    assert!(renames_a_temp("tokio::fs::rename(&temp_path, &path).await"));
    assert!(!renames_a_temp("fs::rename(staged.path(), &snapshot)"));
    assert!(!renames_a_temp("std::fs::rename(target, &candidate)"));
    assert!(!renames_a_temp("std::fs::rename(&old, &tmp_dir)"));
}

#[test]
fn stringified_url_errors_fire_and_described_ones_pass() {
    let sample = "let resp = req.send().map_err(|e| e.to_string())?;\n\
                      .send()\n\
                      .map_err(|e| format!(\"{path}: {e}\"))?;\n\
                      let v: Value = resp.json().map_err(|e| Error::Http(e.to_string()))?;\n\
                      .send()\n\
                      .map_err(|e| lwy_http::describe_error(&e))?;\n\
                      .send()\n\
                      .map_err(request_failed)?;\n\
                      .post(url)\n\
                      .map_err(|e| e.to_string())?;\n\
                      // .send().map_err(|e| e.to_string()) in a comment is ignored\n";
    let found = lines_where(sample, "x.rs", stringified_url_error);
    let lines: Vec<&str> = found
        .iter()
        .map(|hit| &hit[..hit.find(": ").unwrap()])
        .collect();
    assert_eq!(lines, ["x.rs:1", "x.rs:3", "x.rs:4"], "{found:?}");
    assert!(uses_outbound_client("use lwy_http::blocking::Client;"));
    assert!(!uses_outbound_client("let out = run(cmd).text();"));
}

#[test]
fn kit_ownership_guards_fire_and_allow_delegating_calls() {
    assert!(hand_rolled_constant_time_eq(
        "fn constant_time_eq(a: &[u8], b: &[u8]) -> bool"
    ));
    assert!(hand_rolled_constant_time_eq("use subtle::ConstantTimeEq;"));
    assert!(!hand_rolled_constant_time_eq(
        "lwy_server::constant_time_eq(a, b)"
    ));

    assert!(direct_lwy_http_client(
        "const P: Purpose = lwy_http::Purpose::new(\"ad-hoc\");"
    ));
    assert!(direct_lwy_http_client(
        "lwy_http::Client::new(p, &pol, hook)"
    ));
    assert!(!direct_lwy_http_client(
        "lwy_http_egress::async_client(Purpose::ModelProxy, &[u])"
    ));

    assert!(joins_root_runtime_literal(
        "let dir = home.join(\".runtime\");"
    ));
    assert!(!joins_root_runtime_literal(
        "let dir = Layout::new(home).runtime();"
    ));
}
