//! Rejected fixture: one call through each `allow-invalid = true` path of `rust/clippy.toml`.
//! Clippy must report every one; `rust/allow-invalid-check.sh` names any it did not.

#![allow(dead_code, unused_must_use, reason = "each call exists only to be reported")]

/// The clock entries: lwy-time's wall clock and the `time` crate's ambient readers.
pub fn clocks() {
    let _ = lwy_time::SystemClock::new();
    let _ = time::OffsetDateTime::now_utc();
    let _ = time::OffsetDateTime::now_local();
    let _ = time::UtcDateTime::now();
}

/// The async subprocess entries.
pub async fn subprocesses() {
    let mut command = tokio::process::Command::new("true");
    let _ = command.output().await;
    let _ = command.status().await;
    let _ = command.spawn();
}

/// The outbound HTTP client entries, async and blocking.
pub async fn clients() {
    let _ = reqwest::Client::new();
    let _ = reqwest::Client::builder();
    let _ = reqwest::ClientBuilder::new();
    let _ = reqwest::get("http://127.0.0.1/").await;
    let _ = reqwest::blocking::Client::new();
    let _ = reqwest::blocking::Client::builder();
    let _ = reqwest::blocking::ClientBuilder::new();
    let _ = reqwest::blocking::get("http://127.0.0.1/");
}

/// The lock and event-sink entries.
pub fn locks_and_sinks() {
    // SAFETY: an invalid descriptor; the call only has to exist for Clippy.
    let _ = unsafe { libc::flock(-1, libc::LOCK_EX) };
    let _ = lwy_diag::NdjsonSink::new();
}
