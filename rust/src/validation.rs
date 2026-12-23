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

#[cfg(test)]
mod tests {
    use crate::{Date, DateTime};

    // A year is sextile if its year0 has the remainder 2 modulo 4.
    // i64::MAX is 3 modulo 4 and i64::MIN is 0 modulo 4.
    // The years of these tests are outside the table of equinoxes.

    #[test]
    fn test_extreme_years_do_not_overflow_in_the_validation() {
        for (year0, last_day0) in [
            (i64::MAX, 4),
            (i64::MAX - 1, 5),
            (i64::MIN, 4),
            (i64::MIN + 2, 5),
        ] {
            assert!(Date::try_from_ymd0(year0, 12, 0).is_some(), "{year0}");
            assert!(
                Date::try_from_ymd0(year0, 12, last_day0).is_some(),
                "{year0}"
            );
            assert!(
                Date::try_from_ymd0(year0, 12, last_day0 + 1).is_none(),
                "{year0}"
            );
            assert!(Date::try_from_ymd0(year0, 12, 30).is_none(), "{year0}");
            assert!(Date::try_from_ymd0(year0, 11, 29).is_some(), "{year0}");
            assert!(Date::try_from_ymd0(year0, 11, 30).is_none(), "{year0}");
            assert!(DateTime::try_from_ymd0(year0, 12, 0).is_some(), "{year0}");
            assert!(
                DateTime::try_from_ymd0(year0, 12, last_day0).is_some(),
                "{year0}"
            );
            assert!(
                DateTime::try_from_ymd0(year0, 12, last_day0 + 1).is_none(),
                "{year0}"
            );
        }
    }

    #[test]
    fn test_try_from_ymd0_rejects_the_sixth_complementary_day_of_i64_max() {
        // The wrapped subtraction of the year starts accepted this date in a release build.
        assert_eq!(Date::try_from_ymd0(i64::MAX, 12, 5), None);
        assert_eq!(DateTime::try_from_ymd0(i64::MAX, 12, 5), None);
    }

    #[test]
    fn test_try_from_ymd_with_extreme_years() {
        // The year i64::MAX has the year0 i64::MAX - 1, a sextile year.
        assert!(Date::try_from_ymd(i64::MAX, 13, 6).is_some());
        assert!(Date::try_from_ymd(i64::MAX, 13, 7).is_none());
        // The year i64::MIN has the year0 i64::MIN, a year with 365 days.
        assert!(Date::try_from_ymd(i64::MIN, 13, 5).is_some());
        assert!(Date::try_from_ymd(i64::MIN, 13, 6).is_none());
    }

    #[test]
    #[should_panic(expected = "day0 must be in [0, 4] for month0 12 of year0 9223372036854775807")]
    fn test_from_ymd0_panics_for_the_sixth_complementary_day_of_i64_max() {
        Date::from_ymd0(i64::MAX, 12, 5);
    }

    #[test]
    fn test_distant_year_does_not_use_an_entry_of_the_table() {
        // The index of this year in the table is 2^32 + 1416. On a 32-bit target,
        // a cast before the bounds check gives the last entry of the table.
        // The year follows the rule of the fallback. It has 365 days.
        let year0 = 4_294_968_503;
        assert_eq!(Date::try_from_ymd0(year0, 12, 30), None);
        assert_eq!(Date::try_from_ymd0(year0, 12, 5), None);
        assert!(Date::try_from_ymd0(year0, 12, 4).is_some());
        assert_eq!(DateTime::try_from_ymd0(year0, 12, 30), None);
        // The year before is sextile. It has 366 days.
        assert!(Date::try_from_ymd0(year0 - 1, 12, 5).is_some());
        assert_eq!(Date::try_from_ymd0(year0 - 1, 12, 6), None);
        assert_eq!(Date::try_from_ymd0(year0 - 1, 12, 30), None);
    }
}
