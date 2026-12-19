//! The one injected clock shape, mirroring the Apple kit's `LwyClock`.
//!
//! Library code never reads the wall clock: it takes a `now: SystemTime` value or a
//! [`Clock`]. A host builds the one [`SystemClock`] at its edge (the shared Clippy configuration
//! disallows `SystemClock::new` and `SystemTime::now` elsewhere) and passes it on; a test passes a
//! [`FixedClock`].

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// A source of the current wall-clock instant.
pub trait Clock: Send + Sync {
    /// The current instant.
    fn now(&self) -> SystemTime;
}

/// A clock shared across tasks and handlers.
pub type SharedClock = Arc<dyn Clock>;

/// The process wall clock: the one reader of `SystemTime::now` in lwy programs.
#[derive(Debug, Clone, Copy)]
pub struct SystemClock {
    _host_only: (),
}

impl SystemClock {
    /// The wall clock. Only a host builds it (Clippy disallows this call elsewhere); everything
    /// else receives it as a [`Clock`].
    #[expect(
        clippy::new_without_default,
        reason = "a Default impl would let generic code build the wall clock past the host lint"
    )]
    pub const fn new() -> Self {
        Self { _host_only: () }
    }
}

impl Clock for SystemClock {
    #[expect(
        clippy::disallowed_methods,
        reason = "SystemClock is the one reader of the process wall clock"
    )]
    fn now(&self) -> SystemTime {
        SystemTime::now()
    }
}

/// A clock that returns a set instant until it is moved: for tests and replays.
#[derive(Debug)]
pub struct FixedClock {
    now: Mutex<SystemTime>,
}

impl FixedClock {
    /// A clock stopped at `now`.
    pub const fn new(now: SystemTime) -> Self {
        Self {
            now: Mutex::new(now),
        }
    }

    /// A clock stopped at Unix second `seconds`.
    pub fn at_unix_seconds(seconds: i64) -> Self {
        Self::new(from_unix_seconds(seconds))
    }

    /// A clock stopped at Unix millisecond `millis`.
    pub fn at_unix_millis(millis: i64) -> Self {
        Self::new(from_unix_millis(millis))
    }

    /// Move the clock to `now`.
    pub fn set(&self, now: SystemTime) {
        *self.now.lock().unwrap_or_else(PoisonError::into_inner) = now;
    }

    /// Move the clock forward by `by`.
    pub fn advance(&self, by: Duration) {
        let mut now = self.now.lock().unwrap_or_else(PoisonError::into_inner);
        *now += by;
    }
}

impl Clock for FixedClock {
    fn now(&self) -> SystemTime {
        *self.now.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Whole seconds since the Unix epoch; 0 for an instant before it.
pub fn unix_seconds(at: SystemTime) -> i64 {
    at.duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}

/// Whole milliseconds since the Unix epoch; 0 for an instant before it.
pub fn unix_millis(at: SystemTime) -> u64 {
    at.duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

/// The instant `seconds` after (before, when negative) the Unix epoch.
pub fn from_unix_seconds(seconds: i64) -> SystemTime {
    let magnitude = Duration::from_secs(seconds.unsigned_abs());
    if seconds >= 0 {
        UNIX_EPOCH + magnitude
    } else {
        UNIX_EPOCH - magnitude
    }
}

/// The instant `millis` milliseconds after (before, when negative) the Unix epoch.
pub fn from_unix_millis(millis: i64) -> SystemTime {
    let magnitude = Duration::from_millis(millis.unsigned_abs());
    if millis >= 0 {
        UNIX_EPOCH + magnitude
    } else {
        UNIX_EPOCH - magnitude
    }
}
