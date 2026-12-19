//! Hand-rolled work a platform kit owns: civil-date math (`lwy-time`), a temp-then-rename
//! (`lwy-fs`), a request error stringified with its URL (`lwy-http`), constant-time comparison
//! or direct `subtle` use (`lwy-server`), direct `lwy-http` client construction, and a hardcoded
//! `.runtime` path owned by the layout boundary types. [`uses_outbound_client`] identifies the
//! files in which the URL-error shape applies.

const DATE_CONSTANTS: &[&str] = &[
    "719468",
    "719_468",
    "146097",
    "146_097",
    "2440588",
    "2_440_588",
];
const DATE_FORMATS: &[&str] = &[":04}-{", "{y:04}", ":04}{:02}", "}T{:02}"];

/// Hand-rolled civil-date math (the era constants of Hinnant's algorithm, the Julian day of the
/// Unix epoch) or timestamp text (a zero-padded year, a `T` date-time join) that `lwy-time` owns.
/// Check it in production code only; a test may spell an expected timestamp.
pub fn hand_rolled_date(code: &str) -> bool {
    DATE_CONSTANTS
        .iter()
        .chain(DATE_FORMATS)
        .any(|shape| code.contains(shape))
}

/// A hand-rolled write-a-temp-then-rename: a `rename(` whose source (its first argument) names
/// `tmp` or `temp`. `lwy_fs::atomic_write` (or the streamed `atomic_write_with`) owns the sync
/// before the rename, the mode before the first byte, and the temp file's removal on failure. A
/// rename of an existing file or directory (a staged tree, a backup) is a move and passes.
/// Check it in production code only; a test may rename freely.
pub fn renames_a_temp(code: &str) -> bool {
    code.match_indices("rename(").any(|(at, call)| {
        let source = code[at + call.len()..].split(',').next().unwrap_or("");
        let source = source.to_ascii_lowercase();
        source.contains("tmp") || source.contains("temp")
    })
}

/// Calls whose error is a `reqwest::Error` carrying the request URL.
const URL_ERRORS: &[&str] = &[".send()", ".json()", ".text()", ".bytes()"];

/// Closure bodies that put the error's own text into a message.
const STRINGIFIES: &[&str] = &["to_string()", "format!"];

/// Whether a file's `text` uses an outbound HTTP client, so [`stringified_url_error`] applies.
pub fn uses_outbound_client(text: &str) -> bool {
    text.contains("lwy_http") || text.contains("reqwest")
}

/// A `.map_err(..)` that stringifies its error (`to_string()` or `format!`) after a request send
/// or a response read (`.send()`, `.json()`, `.text()`, `.bytes()`) on the same line or ending
/// `previous`. `reqwest::Error` displays the request URL, which may carry a secret; report
/// `lwy_http::describe_error`'s static category instead. Check it in files that
/// [`uses_outbound_client`].
pub fn stringified_url_error(code: &str, previous: &str) -> bool {
    let Some(at) = code.find(".map_err(") else {
        return false;
    };
    let after_url_call = URL_ERRORS
        .iter()
        .any(|call| code[..at].contains(call) || previous.ends_with(call));
    after_url_call && STRINGIFIES.iter().any(|s| code[at..].contains(s))
}

/// A hand-rolled constant-time comparison (`fn constant_time_eq(`) or direct `subtle` usage
/// outside `lwy-server`. Every token and pairing-code comparison goes through
/// `lwy_server::constant_time_eq`.
pub fn hand_rolled_constant_time_eq(code: &str) -> bool {
    code.contains("fn constant_time_eq(")
        || code.contains("subtle::ConstantTimeEq")
        || code.contains("use subtle::")
}

/// A direct `lwy_http::Purpose::new(` or `lwy_http::Client::new(` call outside the repository's
/// egress purpose table (`lwy-http-egress`) or kit/provider owners.
pub fn direct_lwy_http_client(code: &str) -> bool {
    code.contains("lwy_http::Purpose::new(") || code.contains("lwy_http::Client::new(")
}

/// A hardcoded `.join(".runtime")` outside the layout owner (`lwy_types::Layout` /
/// `BoundaryUnit`). Root runtime paths belong to `Layout::runtime*`; boundary runtime paths
/// belong to `BoundaryUnit::runtime_*`.
pub fn joins_root_runtime_literal(code: &str) -> bool {
    code.contains(".join(\".runtime\")")
}

#[cfg(test)]
mod tests {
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
}
