//! Rejected fixture: terminal output must go through the one writer, not a print macro.

/// Reports a total the forbidden way.
pub fn report(total: u32) -> u32 {
    println!("total {total}");
    total
}
