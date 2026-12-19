//! Stub of lwy-diag's `NdjsonSink` (libs/rust `crates/lwy-diag/src/sink.rs`).

pub use sink::NdjsonSink;

mod sink {
    /// The event stream sink.
    pub struct NdjsonSink;

    impl NdjsonSink {
        /// Opens the stream; lwy opens it only through its event-stream owner.
        #[allow(clippy::new_without_default, reason = "a stub; only the path matters")]
        pub fn new() -> Self {
            Self
        }
    }
}
