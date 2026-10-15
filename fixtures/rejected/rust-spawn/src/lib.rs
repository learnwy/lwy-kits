//! Rejected fixture: a subprocess runs through `lwy-proc` (timeout, process-group kill, output
//! cap), never through `std::process::Command` directly.

use std::process::Command;

/// Reads the branch the forbidden way: no timeout, unbounded output.
pub fn branch() -> Option<String> {
    let output = Command::new("git")
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .output()
        .ok()?;
    String::from_utf8(output.stdout).ok()
}

/// Starts a child the forbidden way: nothing owns its end.
pub fn start() -> bool {
    Command::new("sleep").arg("1").spawn().is_ok()
}
