use super::*;

const SCAN: BlockingScan = BlockingScan {
    calls: &["std::fs::", "fs::", "lwy_proc::", "ProcessGit"],
    helpers: &["blocking", "spawn_blocking"],
};

fn lines(text: &str) -> Vec<usize> {
    blocking_in_async(text, "x.rs", &SCAN)
        .iter()
        .map(|hit| {
            hit["x.rs:".len()..]
                .split(':')
                .next()
                .unwrap()
                .parse()
                .unwrap()
        })
        .collect()
}

#[test]
fn blocking_calls_in_async_bodies_fire() {
    let text = r#"async fn handler(state: State) -> Response {
    let raw = std::fs::read_to_string(&state.path);
    let out = lwy_proc::run_bounded(cmd, input);
    let git = ProcessGit::new();
    Json(raw).into_response()
}
fn router() -> Router {
    get(|| async move { fs::read(&p) })
}
"#;
    assert_eq!(lines(text), [2, 3, 4, 8]);
}

#[test]
fn helpers_sync_code_and_other_runtimes_pass() {
    let text = r#"fn sync_read(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap()
}
async fn handler(state: State) -> Response {
    let raw = blocking(move || std::fs::read_to_string(&state.path)).await;
    let other = tokio::task::spawn_blocking(move || {
        lwy_proc::run_bounded(cmd, input)
    })
    .await;
    let async_read = tokio::fs::read(&p).await;
    let label = "std::fs:: in a string";
    // std::fs::read in a comment
    let c = '{';
    raw
}
trait Port {
    async fn declared(&self);
}
fn after() { std::fs::write(p, b) }
"#;
    assert_eq!(lines(text), Vec::<usize>::new());
}

#[test]
fn a_reasoned_marker_exempts_and_a_bare_one_does_not() {
    let text = "async fn f() {\n    // lwy:blocking-ok a stat of a file the daemon owns\n    \
                std::fs::metadata(p);\n    std::fs::metadata(q); // lwy:blocking-ok\n}\n";
    assert_eq!(lines(text), [4]);
}

#[test]
fn raw_strings_and_lifetimes_do_not_confuse_the_braces() {
    let text = "fn f<'a>(x: &'a str) -> &'a str { r#\"{ async {\"# }\n\
                async fn g() { let s = r\"}\"; std::fs::read(p); }\n";
    assert_eq!(lines(text), [2]);
}
