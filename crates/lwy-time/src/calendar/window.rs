//! Product-neutral recurring UTC time-window and holiday-calendar schedule evaluation.
//!
//! Callers supply pure validated schedules (`UtcTimeWindow`), an optional `HolidayCalendar`
//! (covering a declared local date range with explicit holidays and optional make-up workdays),
//! and an injected Unix timestamp. This module performs no file I/O or policy decisions.

use crate::{CivilDate, DateTime, MinuteOfDay, TimeError, UtcOffset, Weekday};
use std::collections::BTreeSet;

/// A validated recurring UTC time window on a non-empty set of weekdays.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UtcTimeWindow {
    /// Deduplicated UTC weekdays this window applies to.
    pub days: Vec<Weekday>,
    /// Inclusive UTC start minute (`00:00..=23:59`).
    pub start: MinuteOfDay,
    /// Exclusive UTC end minute (`00:01..=24:00`, strictly greater than `start`).
    pub end: MinuteOfDay,
}

impl UtcTimeWindow {
    /// Validate and build a recurring UTC time window.
    pub fn new(
        days: Vec<Weekday>,
        start: MinuteOfDay,
        end: MinuteOfDay,
    ) -> Result<Self, TimeError> {
        if days.is_empty() {
            return Err(TimeError::invalid("time window days must not be empty"));
        }
        if start >= end {
            return Err(TimeError::invalid(
                "time window start must be earlier than end",
            ));
        }
        let mut deduped = Vec::with_capacity(days.len());
        for day in days {
            if !deduped.contains(&day) {
                deduped.push(day);
            }
        }
        Ok(Self {
            days: deduped,
            start,
            end,
        })
    }
}

/// A validated holiday/workday exception calendar covering `[valid_from, valid_through]` in a
/// fixed local [`UtcOffset`].
///
/// Dates outside `[valid_from, valid_through]` receive no exception (fail-closed for callers that
/// exempt holidays from blocked windows).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HolidayCalendar {
    utc_offset: UtcOffset,
    valid_from: CivilDate,
    valid_through: CivilDate,
    holidays: BTreeSet<CivilDate>,
    workdays: BTreeSet<CivilDate>,
}

impl HolidayCalendar {
    /// Validate and construct a holiday calendar. Rejects inverted ranges or dates listed in both
    /// `holidays` and `workdays`.
    pub fn new(
        utc_offset: UtcOffset,
        valid_from: CivilDate,
        valid_through: CivilDate,
        holidays: BTreeSet<CivilDate>,
        workdays: BTreeSet<CivilDate>,
    ) -> Result<Self, TimeError> {
        if valid_from > valid_through {
            return Err(TimeError::invalid(
                "holiday calendar valid_from must be <= valid_through",
            ));
        }
        if holidays.iter().any(|d| workdays.contains(d)) {
            return Err(TimeError::invalid(
                "date cannot appear in both holidays and workdays",
            ));
        }
        Ok(Self {
            utc_offset,
            valid_from,
            valid_through,
            holidays,
            workdays,
        })
    }

    /// Fixed local UTC offset used to map instants to calendar dates.
    pub const fn utc_offset(&self) -> UtcOffset {
        self.utc_offset
    }

    /// Inclusive start of this calendar's coverage range.
    pub const fn valid_from(&self) -> CivilDate {
        self.valid_from
    }

    /// Inclusive end of this calendar's coverage range.
    pub const fn valid_through(&self) -> CivilDate {
        self.valid_through
    }

    /// Whether `date` falls inside `[valid_from, valid_through]`.
    pub fn covers(&self, date: CivilDate) -> bool {
        date >= self.valid_from && date <= self.valid_through
    }

    /// Whether `date` is covered by this calendar and marked as a holiday.
    pub fn is_holiday(&self, date: CivilDate) -> bool {
        self.covers(date) && self.holidays.contains(&date)
    }

    /// Whether `date` is covered by this calendar and marked as a statutory make-up workday.
    pub fn is_workday(&self, date: CivilDate) -> bool {
        self.covers(date) && self.workdays.contains(&date)
    }

    /// Local civil date for `unix_seconds` in this calendar's fixed offset.
    pub fn local_date(&self, unix_seconds: i64) -> CivilDate {
        DateTime::from_unix_seconds(unix_seconds, self.utc_offset).date()
    }
}

/// Why an instant fell inside a blocked window schedule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowBlockReason {
    /// Instant lies directly inside a declared blocked window.
    InWindow,
    /// Instant lies inside the pre-window safety margin immediately before a blocked window.
    PreWindowMargin,
}

/// Pure schedule evaluation outcome for [`evaluate_utc_windows`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowScheduleStatus {
    /// The instant is outside every blocked window and margin.
    Open {
        /// Next Unix timestamp when a blocked window or margin begins, within the scan horizon.
        next_blocked_unix: Option<i64>,
    },
    /// The instant is inside a blocked window or its pre-window margin.
    Blocked {
        /// Whether the instant is inside the window itself or its pre-window margin.
        reason: WindowBlockReason,
        /// Next Unix timestamp when all contiguous blocked intervals end.
        next_open_unix: i64,
        /// Seconds remaining until `next_open_unix` (at least `1`).
        retry_after_secs: u64,
    },
}

#[derive(Debug, Clone, Copy)]
struct RawInterval {
    eff_start: i64,
    raw_start: i64,
    end: i64,
}

#[derive(Debug, Clone, Copy)]
struct MergedInterval {
    eff_start: i64,
    end: i64,
}

/// Evaluate recurring UTC `windows` with `pre_block_margin_secs` and an optional `calendar` at
/// `now_unix`, scanning `forward_scan_days` ahead (clamped to at least `1`) to compute transition
/// timestamps.
pub fn evaluate_utc_windows(
    windows: &[UtcTimeWindow],
    pre_block_margin_secs: u32,
    calendar: Option<&HolidayCalendar>,
    now_unix: i64,
    forward_scan_days: i64,
) -> WindowScheduleStatus {
    let scan_days = forward_scan_days.max(1);
    let raw_intervals = build_intervals(
        windows,
        pre_block_margin_secs,
        calendar,
        now_unix,
        scan_days,
    );
    let merged = merge_intervals(&raw_intervals);

    if let Some(block) = merged
        .iter()
        .find(|iv| now_unix >= iv.eff_start && now_unix < iv.end)
    {
        let in_raw = raw_intervals
            .iter()
            .any(|iv| now_unix >= iv.raw_start && now_unix < iv.end);
        let reason = if in_raw {
            WindowBlockReason::InWindow
        } else {
            WindowBlockReason::PreWindowMargin
        };
        let next_open_unix = block.end;
        let retry_after_secs = u64::try_from((next_open_unix - now_unix).max(1)).unwrap_or(1);
        return WindowScheduleStatus::Blocked {
            reason,
            next_open_unix,
            retry_after_secs,
        };
    }

    let next_blocked_unix = merged
        .iter()
        .filter(|iv| iv.eff_start > now_unix)
        .map(|iv| iv.eff_start)
        .min();
    WindowScheduleStatus::Open { next_blocked_unix }
}

fn build_intervals(
    windows: &[UtcTimeWindow],
    pre_block_margin_secs: u32,
    calendar: Option<&HolidayCalendar>,
    now_unix: i64,
    scan_days: i64,
) -> Vec<RawInterval> {
    let today = CivilDate::from_unix_seconds(now_unix);
    let margin = i64::from(pre_block_margin_secs);
    let mut intervals = Vec::new();
    for offset_days in -1..=scan_days {
        let date = today.add_days(offset_days);
        let day_start = date.to_unix_seconds();
        let utc_weekday = date.weekday();
        for win in windows {
            let raw_start = day_start + win.start.as_seconds();
            let end = day_start + win.end.as_seconds();
            let mid = raw_start + (end - raw_start) / 2;
            if window_applies(win, utc_weekday, mid, calendar) {
                intervals.push(RawInterval {
                    eff_start: raw_start - margin,
                    raw_start,
                    end,
                });
            }
        }
    }
    intervals
}

fn window_applies(
    win: &UtcTimeWindow,
    utc_weekday: Weekday,
    midpoint_unix: i64,
    calendar: Option<&HolidayCalendar>,
) -> bool {
    let day_matches = win.days.contains(&utc_weekday);
    let is_weekday_window = win.days.iter().any(|d| d.is_weekday());
    if let Some(cal) = calendar {
        let local_date = cal.local_date(midpoint_unix);
        if cal.is_holiday(local_date) {
            return false;
        }
        if cal.is_workday(local_date) && is_weekday_window {
            return true;
        }
    }
    day_matches
}

fn merge_intervals(raw: &[RawInterval]) -> Vec<MergedInterval> {
    let mut sorted: Vec<MergedInterval> = raw
        .iter()
        .map(|iv| MergedInterval {
            eff_start: iv.eff_start,
            end: iv.end,
        })
        .collect();
    sorted.sort_by_key(|iv| (iv.eff_start, iv.end));
    let mut merged: Vec<MergedInterval> = Vec::with_capacity(sorted.len());
    for iv in sorted {
        if let Some(last) = merged.last_mut()
            && iv.eff_start <= last.end
        {
            if iv.end > last.end {
                last.end = iv.end;
            }
            continue;
        }
        merged.push(iv);
    }
    merged
}
