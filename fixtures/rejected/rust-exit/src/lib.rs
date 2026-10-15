//! Rejected fixture: the process edge returns its exit status from `main` as an `ExitCode`,
//! never ends the process with `std::process::exit`.

/// Ends the process the forbidden way: destructors never run, buffered output is lost.
pub fn give_up() -> ! {
    std::process::exit(1)
}
