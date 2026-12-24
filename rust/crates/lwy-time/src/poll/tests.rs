use super::*;
use crate::FixedClock;

const STEP: Duration = Duration::from_millis(200);

#[test]
fn a_ready_condition_never_pauses() {
    let mut pauses = Vec::new();
    let ready = poll_until(
        STEP,
        Duration::from_secs(1),
        &mut SleepBudget::new(|by| pauses.push(by)),
        || true,
    );
    assert!(ready);
    assert!(pauses.is_empty());
}

#[test]
fn the_condition_is_checked_after_each_pause_until_it_holds() {
    let mut checks = 0;
    let mut slept = Duration::ZERO;
    let ready = poll_until(
        STEP,
        Duration::from_secs(10),
        &mut SleepBudget::new(|by| slept += by),
        || {
            checks += 1;
            checks == 3
        },
    );
    assert!(ready);
    assert_eq!(slept, STEP * 2);
}

#[test]
fn the_budget_ends_with_a_final_check_and_no_overshoot() {
    let mut pauses = Vec::new();
    let mut checks = 0;
    let ready = poll_until(
        STEP,
        Duration::from_millis(500),
        &mut SleepBudget::new(|by| pauses.push(by)),
        || {
            checks += 1;
            false
        },
    );
    assert!(!ready);
    // 200 + 200 + the 100 left of the budget, then one last check.
    assert_eq!(pauses.iter().sum::<Duration>(), Duration::from_millis(500));
    assert_eq!(pauses.last(), Some(&Duration::from_millis(100)));
    assert_eq!(checks, pauses.len() + 1);
}

#[test]
fn a_clock_pacer_counts_slow_checks_against_the_budget() {
    let clock = FixedClock::at_unix_seconds(1_000);
    let mut pauses = 0;
    let ready = poll_until(
        STEP,
        Duration::from_secs(3),
        &mut ClockPacer::new(&clock, |_| pauses += 1),
        || {
            // Each check takes two seconds and never succeeds.
            clock.advance(Duration::from_secs(2));
            false
        },
    );
    assert!(!ready);
    assert_eq!(pauses, 1, "the second check already spent the budget");
}
