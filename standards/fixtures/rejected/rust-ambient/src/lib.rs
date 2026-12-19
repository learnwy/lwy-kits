//! Rejected fixture: library code must take the home directory and the time as parameters, not
//! read them from the process.

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Finds the configuration directory the forbidden way.
pub fn config_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config"))
}

/// Stamps a record the forbidden way.
pub fn stamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}
