//! Stub of lwy-time's `SystemClock` (libs/rust `crates/lwy-time/src/clock.rs`).

pub use clock::SystemClock;

mod clock {
    /// The wall clock.
    pub struct SystemClock;

    impl SystemClock {
        /// Built only at a host.
        #[allow(clippy::new_without_default, reason = "mirrors the kit")]
        pub const fn new() -> Self {
            Self
        }
    }
}
