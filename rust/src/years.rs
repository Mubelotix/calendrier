use crate::{REPUBLICAN_SECONDS_PER_DAY, equinoxes::TIMESTAMPS};

// Year starts and timestamps are computed with `i128` intermediate values.
// A year start for a year0 near the limits of `i64` does not fit in `i64`:
// the largest `i64` timestamp is about 2.5e11 years after the epoch.
// With `i128`, no multiplication in this module overflows for any `i64` input.

const SECONDS_PER_DAY_WIDE: i128 = REPUBLICAN_SECONDS_PER_DAY as i128;

fn try_year_starts0(republican_year0: i128) -> Option<i128> {
    let index = republican_year0 + 209;
    if index < 0 || index as usize >= TIMESTAMPS.len() {
        None
    } else {
        let ts = TIMESTAMPS[index as usize];
        Some((ts - ts.rem_euclid(REPUBLICAN_SECONDS_PER_DAY)) as i128)
    }
}

/// Returns the timestamp of the start of the given year, counted from 1.
///
/// See [`get_year_start0`] for the behavior with extreme years.
pub fn get_year_start(republican_year: i64) -> i64 {
    get_year_start0(republican_year0(republican_year))
}

fn republican_year0(republican_year: i64) -> i64 {
    if republican_year > 0 {
        republican_year - 1
    } else {
        republican_year
    }
}

/// Returns the start of a year as an exact `i128` value.
///
/// Years inside the equinox table use the table.
/// Other years use the Gregorian-like leap rule (one sextile year every four years), anchored on the table edges.
fn year_start0_wide(republican_year0: i128) -> i128 {
    try_year_starts0(republican_year0).unwrap_or_else(|| {
        if republican_year0 >= 0 {
            let sextile_years_since_1208 = (republican_year0 + 1 - 1208) / 4;
            let standard_years_since_1208 = republican_year0 + 1 - 1208 - sextile_years_since_1208;
            let days_since_1208 = sextile_years_since_1208 * 366 + standard_years_since_1208 * 365;
            year_start0_wide(1207) + days_since_1208 * SECONDS_PER_DAY_WIDE
        } else {
            let sextile_years_since_m210 = -(republican_year0 + 210) / 4;
            let standard_years_since_m210 = -(republican_year0 + 210) - sextile_years_since_m210;
            let days_since_m210 = sextile_years_since_m210 * 366 + standard_years_since_m210 * 365;
            year_start0_wide(-209) - (days_since_m210 + 366) * SECONDS_PER_DAY_WIDE
        }
    })
}

fn saturate(value: i128) -> i64 {
    value.clamp(i64::MIN as i128, i64::MAX as i128) as i64
}

/// Returns the timestamp of the start of the given year, counted from 0.
///
/// The result is exact when it fits in an `i64`.
/// This is the case for years between about -2.5e11 and 2.5e11.
/// For years further away, the result saturates at `i64::MIN` or `i64::MAX`.
/// This function never panics and never wraps.
pub fn get_year_start0(republican_year0: i64) -> i64 {
    saturate(year_start0_wide(republican_year0 as i128))
}

/// Returns the number of days of the given year, counted from 1.
///
/// The result is 365 or 366 for every year.
pub fn get_day_count(republican_year: i64) -> i64 {
    get_day_count0(republican_year0(republican_year))
}

fn get_day_count0(republican_year0: i64) -> i64 {
    let year_start = year_start0_wide(republican_year0 as i128);
    let next_year_start = year_start0_wide(republican_year0 as i128 + 1);
    ((next_year_start - year_start) / SECONDS_PER_DAY_WIDE) as i64
}

const AVERAGE_SECONDS_PER_YEAR: i64 =
    (4 * 365 * REPUBLICAN_SECONDS_PER_DAY + REPUBLICAN_SECONDS_PER_DAY) / 4;

/// Estimates the year that contains a timestamp, using floor division by the average year length.
fn estimate_year0(ts: i128) -> i128 {
    ts.div_euclid(AVERAGE_SECONDS_PER_YEAR as i128)
}

/// Finds the year that contains a timestamp.
///
/// Returns the year0 and the number of seconds between the start of that year and the timestamp.
/// The second value is in `0..366 * 100000`.
/// This function is exact for every `i64` timestamp, including `i64::MIN` and `i64::MAX`.
///
/// The estimate uses floor division by the average year length.
/// Year lengths are 365 or 366 days and the equinox table deviates from the average by a few days.
/// The estimate is therefore wrong by at most one or two years, and the refinement loop runs a few times.
/// Each step of the loop moves the year by one toward the timestamp.
/// Year starts are strictly increasing, so the loop ends.
pub(crate) fn locate_year(ts: i64) -> (i64, i64) {
    let ts = ts as i128;
    let mut year0 = estimate_year0(ts);
    loop {
        let year_start = year_start0_wide(year0);
        if year_start > ts {
            // The predicted year starts after the timestamp.
            year0 -= 1;
            continue;
        }
        let next_year_start = year_start0_wide(year0 + 1);
        if next_year_start <= ts {
            // The predicted year ends before the timestamp.
            year0 += 1;
            continue;
        }
        // The year0 is at most about 2.6e11 in absolute value, so it fits in `i64`.
        // The offset is less than one year, so it fits in `i64` too.
        return (year0 as i64, (ts - year_start) as i64);
    }
}

/// Adds an offset in seconds to the start of a year.
///
/// The result saturates at `i64::MIN` and `i64::MAX` instead of wrapping.
pub(crate) fn year_start0_plus(republican_year0: i64, offset: i128) -> i64 {
    saturate(year_start0_wide(republican_year0 as i128) + offset)
}

pub fn ts_to_year0(ts: i64) -> i64 {
    locate_year(ts).0
}

pub fn ts_to_year(ts: i64) -> i64 {
    let year0 = ts_to_year0(ts);
    if year0 >= 0 { year0 + 1 } else { year0 }
}

#[test]
fn test_year_start() {
    assert_eq!(0, get_year_start(1));
    assert_eq!(365, get_day_count(1));
    assert_eq!(365, get_day_count(2));
    assert_eq!(366, get_day_count(3)); // sextile
    assert_eq!(365, get_day_count(4));
    assert_eq!(365, get_day_count(5));
    assert_eq!(365, get_day_count(6));
    assert_eq!(366, get_day_count(7)); // sextile
    assert_eq!(365, get_day_count(8));
    assert_eq!(365, get_day_count(9));
    assert_eq!(365, get_day_count(10));
    assert_eq!(366, get_day_count(11)); // sextile

    assert_eq!(365, get_day_count(1208));
    assert_eq!(365, get_day_count(1209));
    assert_eq!(365, get_day_count(1210));
    assert_eq!(366, get_day_count(1211)); // sextile

    assert_eq!(365, get_day_count(-211));
    assert_eq!(365, get_day_count(-212));
    assert_eq!(365, get_day_count(-213));
    assert_eq!(366, get_day_count(-214)); // sextile

    // Verify coherence
    let mut previous_year_start = get_year_start(1);
    for year in 2..=10000 {
        let year_start = get_year_start(year);
        assert_eq!(
            year_start,
            previous_year_start + get_day_count(year - 1) * REPUBLICAN_SECONDS_PER_DAY,
            "year {}",
            year
        );
        previous_year_start = year_start;
    }
    let mut next_year_start = get_year_start(-1);
    for year in (-10000..=-2).rev() {
        let year_start = get_year_start(year);
        assert_eq!(
            year_start,
            next_year_start - get_day_count(year) * REPUBLICAN_SECONDS_PER_DAY,
            "year {}",
            year
        );
        next_year_start = year_start;
    }

    // ts to year
    assert_eq!(1, ts_to_year(get_year_start(1)));
    assert_eq!(-1, ts_to_year(-1));
    assert_eq!(1, ts_to_year(1));
    for year0 in -10000..=10000 {
        assert_eq!(year0, ts_to_year0(get_year_start0(year0)));
    }
}

#[cfg(test)]
mod franciade_tests {
    use crate::{Date, DateTime};

    fn date_franciade(year: i64) -> (i64, i64) {
        let date = Date::from_ymd(year, 1, 1);
        (date.franciade0(), date.franciade())
    }

    fn datetime_franciade(year: i64) -> (i64, i64) {
        let datetime = DateTime::from_ymd(year, 1, 1);
        (datetime.franciade0(), datetime.franciade())
    }

    #[test]
    fn known_franciades() {
        for (year, franciade0, franciade) in [
            (-10, -3, -3),
            (-9, -2, -2),
            (-6, -2, -2),
            (-5, -1, -1),
            (-2, -1, -1),
            (-1, 0, 1),
            (1, 0, 1),
            (2, 0, 1),
            (3, 0, 1),
            (4, 1, 2),
            (5, 1, 2),
            (6, 1, 2),
            (7, 1, 2),
            (8, 2, 3),
            (11, 2, 3),
            (12, 3, 4),
        ] {
            assert_eq!(date_franciade(year), (franciade0, franciade), "year {year}");
            assert_eq!(
                datetime_franciade(year),
                (franciade0, franciade),
                "year {year}"
            );
        }
    }

    #[test]
    fn extreme_zero_based_years() {
        for (year0, expected) in [(i64::MIN, i64::MIN / 4), (i64::MAX, i64::MAX / 4 + 1)] {
            assert_eq!(Date::from_ymd0(year0, 0, 0).franciade0(), expected);
            assert_eq!(DateTime::from_ymd0(year0, 0, 0).franciade0(), expected);
        }
    }

    #[test]
    fn every_franciade_contains_four_years() {
        // Years in chronological order. Year 0 does not exist.
        let franciades: Vec<i64> = (-2001..=2000)
            .filter(|year| *year != 0)
            .map(|year| {
                let franciade = date_franciade(year);
                assert_eq!(franciade, datetime_franciade(year), "year {year}");
                franciade.0
            })
            .collect();
        let mut count = 1;
        for pair in franciades.windows(2) {
            if pair[1] == pair[0] {
                count += 1;
            } else {
                assert_eq!(pair[1], pair[0] + 1, "franciades must follow each other");
                assert_eq!(count, 4, "franciade0 {} must contain 4 years", pair[0]);
                count = 1;
            }
        }
    }
}

#[cfg(test)]
mod far_year_tests {
    use super::*;
    use crate::{Date, DateTime, Timestamp};

    const FAR_YEARS: [i64; 17] = [
        100_000,
        100_001,
        1_000_000,
        1_000_001,
        1_000_000_000,
        1_000_000_001,
        200_000_000_000,
        250_000_000_000,
        -100_000,
        -100_001,
        -1_000_000,
        -1_000_001,
        -1_000_000_000,
        -1_000_000_001,
        -200_000_000_000,
        -250_000_000_000,
        123_456_789_012,
    ];

    #[test]
    fn far_year_starts_are_found() {
        for y in FAR_YEARS {
            assert_eq!(y, ts_to_year0(get_year_start0(y)), "start of year {y}");
            assert_eq!(
                y,
                ts_to_year0(get_year_start0(y + 1) - 1),
                "end of year {y}"
            );
        }
    }

    #[test]
    fn far_timestamps_give_valid_dates() {
        for y in FAR_YEARS {
            for ts in [get_year_start0(y), get_year_start0(y + 1) - 1] {
                let datetime = DateTime::from_timestamp(Timestamp { seconds: ts });
                assert!((0..=12).contains(&datetime.num_month0()), "year {y}");
                let days_in_month = if datetime.num_month0() == 12 {
                    get_day_count0(y) - 360
                } else {
                    30
                };
                assert!((0..days_in_month).contains(&datetime.day0()), "year {y}");
                assert_eq!(y, datetime.year0());
                assert_eq!(ts, datetime.timestamp().seconds);
                let date = Date::from_timestamp(Timestamp { seconds: ts });
                assert_eq!(y, date.year0());
                assert_eq!(datetime.num_month0(), date.num_month0());
                assert_eq!(datetime.day0(), date.day0());
            }
        }
    }

    #[test]
    fn extreme_timestamps_do_not_panic() {
        for ts in [i64::MIN, i64::MIN + 1, i64::MAX - 1, i64::MAX] {
            let year0 = ts_to_year0(ts);
            let datetime = DateTime::from_timestamp(Timestamp { seconds: ts });
            assert_eq!(year0, datetime.year0());
            assert!((0..=12).contains(&datetime.num_month0()), "ts {ts}");
            assert!((0..30).contains(&datetime.day0()), "ts {ts}");
            assert_eq!(ts, datetime.timestamp().seconds);
            let _ = datetime.to_string_default();
            let _ = get_day_count0(year0);
            let _ = get_year_start0(year0);
            let _ = get_year_start0(year0 + 1);
        }
    }

    #[test]
    fn extreme_years_do_not_panic() {
        for y in [i64::MIN, i64::MIN + 1, i64::MAX - 1, i64::MAX] {
            let start = get_year_start0(y);
            assert!(start == i64::MIN || start == i64::MAX);
            assert!([365, 366].contains(&get_day_count0(y)));
        }
        assert_eq!(i64::MIN, get_year_start0(i64::MIN));
        assert_eq!(i64::MAX, get_year_start0(i64::MAX));
    }

    #[test]
    fn estimate_is_close_to_the_real_year() {
        // The refinement loop takes one step for each year of error.
        // This test shows that the error stays small at every distance from the epoch.
        let mut bases = vec![0i64, 1208, -210, 5000, -5000];
        bases.extend(FAR_YEARS);
        bases.extend([
            i64::MIN / AVERAGE_SECONDS_PER_YEAR,
            i64::MAX / AVERAGE_SECONDS_PER_YEAR,
        ]);
        for base in bases {
            for y in base.saturating_sub(10)..base.saturating_add(10) {
                let start = year_start0_wide(y as i128);
                for ts in [start, start + 1, year_start0_wide(y as i128 + 1) - 1] {
                    let error = estimate_year0(ts) - y as i128;
                    assert!(error.abs() <= 2, "year {y}: error {error}");
                }
            }
        }
    }

    #[test]
    fn year_lookup_is_monotonic_around_year_boundaries() {
        for base in [
            -250_000_000_000i64,
            -1_000_000_000,
            1_000_000_000,
            250_000_000_000,
        ] {
            let mut previous = ts_to_year0(get_year_start0(base) - 1);
            for y in base..base + 2000 {
                let start = get_year_start0(y);
                assert_eq!(previous + 1, ts_to_year0(start));
                previous = ts_to_year0(start);
                assert_eq!(previous, ts_to_year0(get_year_start0(y + 1) - 1));
            }
        }
    }
}
