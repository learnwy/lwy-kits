//! Time values, formats, and the injected clock, with no product knowledge.
//!
//! - `clock`    -- the one clock shape: [`Clock`] (`now() -> SystemTime`), [`SystemClock`] (the
//!   only reader of the process wall clock) and [`FixedClock`] for tests; Unix-epoch conversions
//! - `civil`    -- proleptic Gregorian dates: [`CivilDate`] ⇄ days since 1970-01-01 (Howard
//!   Hinnant's algorithms), `YYYY-MM-DD` / `YYYYMMDD` text, [`Weekday`], ISO weeks
//! - `datetime` -- wall-clock components of an instant at a fixed [`UtcOffset`]
//! - `rfc3339`  -- RFC 3339 text: UTC formatting at second or millisecond precision, and parsing
//!   with any offset and fraction
//! - `duration` -- `<n><unit>` duration text (`30m`, `1.5h`) to whole seconds

#![deny(missing_docs)]

mod civil;
mod clock;
mod datetime;
pub mod duration;
mod error;
mod rfc3339;

pub use civil::{CivilDate, IsoWeek, SECONDS_PER_DAY, Weekday};
pub use clock::{
    Clock, FixedClock, SharedClock, SystemClock, from_unix_millis, from_unix_seconds, unix_millis,
    unix_seconds,
};
pub use datetime::{DateTime, UtcOffset};
pub use error::TimeError;
pub use rfc3339::{
    UnixTime, format_rfc3339_millis, format_rfc3339_seconds, format_unix_millis,
    format_unix_seconds, parse_rfc3339,
};
