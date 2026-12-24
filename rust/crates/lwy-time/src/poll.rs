//! Waiting for a condition: check, pause a step, check again, until a time budget is spent.
//!
//! The wait reads no ambient time. A [`Pacer`] says how much of the budget is spent and pauses;
//! [`SleepBudget`] counts only the pauses it made, and [`ClockPacer`] measures with an injected
//! [`Clock`], so slow checks spend the budget too. Both pause through a sleep function the host
//! passes in (`std::thread::sleep`, or a fake in tests).

use std::time::{Duration, SystemTime};

use crate::Clock;

/// How a poll measures the time it has spent and pauses between checks.
pub trait Pacer {
    /// The part of the budget spent so far.
    fn elapsed(&self) -> Duration;
    /// Pause for `by` before the next check.
    fn pause(&mut self, by: Duration);
}

/// A budget counted in pauses: check time is free, so the wait never reads a clock.
pub struct SleepBudget<S: FnMut(Duration)> {
    slept: Duration,
    sleep: S,
}

impl<S: FnMut(Duration)> SleepBudget<S> {
    /// A budget that pauses with `sleep`.
    pub const fn new(sleep: S) -> Self {
        Self {
            slept: Duration::ZERO,
            sleep,
        }
    }
}

impl<S: FnMut(Duration)> Pacer for SleepBudget<S> {
    fn elapsed(&self) -> Duration {
        self.slept
    }

    fn pause(&mut self, by: Duration) {
        (self.sleep)(by);
        self.slept += by;
    }
}

/// A budget measured on a clock from the moment the pacer is built, so check time counts. A
/// clock that moves backwards reads as no time spent.
pub struct ClockPacer<'a, S: FnMut(Duration)> {
    clock: &'a dyn Clock,
    started: SystemTime,
    sleep: S,
}

impl<'a, S: FnMut(Duration)> ClockPacer<'a, S> {
    /// A pacer measuring on `clock` from now and pausing with `sleep`.
    pub fn new(clock: &'a dyn Clock, sleep: S) -> Self {
        Self {
            clock,
            started: clock.now(),
            sleep,
        }
    }
}

impl<S: FnMut(Duration)> Pacer for ClockPacer<'_, S> {
    fn elapsed(&self) -> Duration {
        self.clock
            .now()
            .duration_since(self.started)
            .unwrap_or_default()
    }

    fn pause(&mut self, by: Duration) {
        (self.sleep)(by);
    }
}

/// Check `ready` until it holds or `timeout` of the pacer's budget is spent, pausing `step`
/// (never past the budget) between checks. There is always a check after the last pause, so a
/// condition that comes true at the deadline is seen. Returns whether `ready` held.
pub fn poll_until(
    step: Duration,
    timeout: Duration,
    pacer: &mut impl Pacer,
    mut ready: impl FnMut() -> bool,
) -> bool {
    loop {
        if ready() {
            return true;
        }
        let elapsed = pacer.elapsed();
        if elapsed >= timeout {
            return false;
        }
        pacer.pause(step.min(timeout - elapsed));
    }
}

#[cfg(test)]
mod tests;
