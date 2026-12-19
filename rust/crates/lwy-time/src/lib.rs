//! Time values, formats, and the injected clock, with no product knowledge.
//!
//! - `clock`    -- the one clock shape: [`Clock`] (`now() -> SystemTime`), [`SystemClock`] (the
//!   only reader of the process wall clock) and [`FixedClock`] for tests; Unix-epoch conversions
//! - `civil`    -- proleptic Gregorian dates: [`CivilDate`] ⇄ days since 1970-01-01 (Howard
//!   Hinnant's algorithms), `YYYY-MM-DD` / `YYYYMMDD` text, [`Weekday`], ISO weeks
//! - `time_of_day` -- validated minute offsets and `HH:MM` text (`00:00`..`24:00`)
//! - `offset`   -- a fixed [`UtcOffset`] and its configuration text (`+08:00`, `-0530`, `Z`)
//! - `datetime` -- wall-clock components of an instant at a fixed offset
//! - `rfc3339`  -- RFC 3339 text: UTC formatting at second or millisecond precision, and parsing
//!   with any offset and fraction
//! - `duration` -- `<n><unit>` duration text (`30m`, `1.5h`) to whole seconds, and the compact
//!   `1h2m` form back
//! - `error`    -- [`TimeError`] for malformed text or out-of-range values
//! - `poll`     -- [`poll_until`] a condition holds, on an injected [`Pacer`] (sleep-counted or
//!   clock-measured)
//! - `window`   -- recurring UTC windows, holiday/workday calendars, and schedule status

#![deny(missing_docs)]

mod calendar;
mod clock;
pub mod duration;
mod error;
mod offset;
mod poll;
mod zone;

pub use calendar::civil::{CivilDate, IsoWeek, SECONDS_PER_DAY, Weekday};
pub use calendar::datetime::DateTime;
pub use calendar::rfc3339::{
    UnixTime, format_rfc3339_millis, format_rfc3339_seconds, format_unix_millis,
    format_unix_seconds, format_unix_seconds_at, offset_suffix, parse_rfc3339,
};
pub use calendar::time_of_day::{MINUTES_PER_DAY, MinuteOfDay};
pub use calendar::window::{
    HolidayCalendar, UtcTimeWindow, WindowBlockReason, WindowScheduleStatus, evaluate_utc_windows,
};
pub use clock::{
    Clock, FixedClock, SharedClock, SystemClock, from_unix_millis, from_unix_seconds, unix_millis,
    unix_seconds,
};
pub use error::TimeError;
pub use offset::UtcOffset;
pub use poll::{ClockPacer, Pacer, SleepBudget, poll_until};
pub use zone::{ReaderZone, UnknownZone};
