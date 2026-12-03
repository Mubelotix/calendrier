//! Checks shared by the constructors of `Date` and `DateTime`.

use crate::{SECONDS_PER_DAY, get_day_count0};
use core::fmt;

/// Reason why a date or a time is invalid.
///
/// The `base` fields hold the number of the first month and of the first day.
/// It is 1 for the constructors that start counting at 1 (`from_ymd`).
/// It is 0 for the constructors that start counting at 0 (`from_ymd0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InvalidDate {
    YearZero,
    Month {
        base: i64,
    },
    Day {
        base: i64,
        last: i64,
        month: i64,
        year: i64,
    },
    Time {
        name: &'static str,
        last: i64,
    },
}

impl fmt::Display for InvalidDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            InvalidDate::YearZero => write!(f, "year cannot be 0"),
            InvalidDate::Month { base: 0 } => write!(f, "month0 must be in [0, 12]"),
            InvalidDate::Month { base } => write!(f, "month must be in [{base}, {}]", 12 + base),
            InvalidDate::Day {
                base: 0,
                last,
                month,
                year,
            } => write!(
                f,
                "day0 must be in [0, {last}] for month0 {month} of year0 {year}"
            ),
            InvalidDate::Day {
                base,
                last,
                month,
                year,
            } => write!(
                f,
                "day must be in [{base}, {last}] for month {month} of year {year}"
            ),
            InvalidDate::Time { name, last } => write!(f, "{name} must be in [0, {last}]"),
        }
    }
}

/// Returns the value, or panics with the reason of the error.
///
/// With `#[track_caller]`, the panic location is the caller of the public constructor.
/// A closure passed to `unwrap_or_else` would report a location in this crate instead.
#[track_caller]
pub(crate) fn unwrap_valid<T>(result: Result<T, InvalidDate>) -> T {
    match result {
        Ok(value) => value,
        Err(error) => panic!("{error}"),
    }
}

/// Returns the number of days in a month: 30, or 5 or 6 for the Sansculottides.
///
/// The month must be in [0, 12].
fn days_in_month0(year0: i64, month0: i64) -> i64 {
    if month0 < 12 {
        30
    } else {
        get_day_count0(year0) - 12 * 30
    }
}

/// Checks a month and a day, counted from `base`, in the year `year0`.
pub(crate) fn validate_month_day(
    year0: i64,
    month: i64,
    day: i64,
    base: i64,
) -> Result<(), InvalidDate> {
    if !(base..=12 + base).contains(&month) {
        return Err(InvalidDate::Month { base });
    }
    let last = days_in_month0(year0, month - base) - 1 + base;
    if !(base..=last).contains(&day) {
        return Err(InvalidDate::Day {
            base,
            last,
            month,
            year: if base == 1 && year0 >= 0 {
                year0 + 1
            } else {
                year0
            },
        });
    }
    Ok(())
}

/// Checks an hour, a minute and a second.
pub(crate) fn validate_time(hour: i64, minute: i64, second: i64) -> Result<(), InvalidDate> {
    const HOURS_PER_DAY: i64 = SECONDS_PER_DAY / 10000;
    if !(0..HOURS_PER_DAY).contains(&hour) {
        return Err(InvalidDate::Time {
            name: "hour",
            last: HOURS_PER_DAY - 1,
        });
    }
    if !(0..100).contains(&minute) {
        return Err(InvalidDate::Time {
            name: "minute",
            last: 99,
        });
    }
    if !(0..100).contains(&second) {
        return Err(InvalidDate::Time {
            name: "second",
            last: 99,
        });
    }
    Ok(())
}
