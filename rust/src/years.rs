use crate::{equinoxes::TIMESTAMPS, REPUBLICAN_SECONDS_PER_DAY};

/// Returns the position of a year in the table of equinoxes.
///
/// The first entry of the table is the year0 -209.
/// Returns `None` if the table does not cover the year.
///
/// The comparison with the length of the table uses `i64`.
/// A cast to `usize` before the comparison would drop the high bits on a 32-bit target.
/// A distant year could then use the entry of a year in the table.
fn table_index(republican_year0: i64) -> Option<usize> {
    let index = republican_year0.checked_add(209)?;
    if index < 0 || index >= TIMESTAMPS.len() as i64 {
        None
    } else {
        Some(index as usize)
    }
}

fn year_start_in_table(index: usize) -> i64 {
    let ts = TIMESTAMPS[index];
    ts - ts.rem_euclid(REPUBLICAN_SECONDS_PER_DAY)
}

fn try_year_starts0(republican_year0: i64) -> Option<i64> {
    Some(year_start_in_table(table_index(republican_year0)?))
}

/// Returns the timestamp of the first second of a year.
///
/// Years are numbered from 1: year 1 follows year -1. Year 0 does not exist.
///
/// # Panics
///
/// Panics if the year is 0.
pub fn get_year_start(republican_year: i64) -> i64 {
    get_year_start0(republican_year0(republican_year))
}

/// Converts a year to a year counted from 0.
///
/// Returns `None` for year 0, because year 0 does not exist.
pub(crate) const fn try_republican_year0(republican_year: i64) -> Option<i64> {
    if republican_year > 0 {
        Some(republican_year - 1)
    } else if republican_year < 0 {
        Some(republican_year)
    } else {
        None
    }
}

fn republican_year0(republican_year: i64) -> i64 {
    match try_republican_year0(republican_year) {
        Some(republican_year0) => republican_year0,
        None => panic!("year cannot be 0"),
    }
}

pub fn get_year_start0(republican_year0: i64) -> i64 {
    try_year_starts0(republican_year0).unwrap_or_else(|| {
        if republican_year0 >= 0 {
            let sextile_years_since_1208 = (republican_year0 + 1 - 1208) / 4;
            let standard_years_since_1208 = republican_year0 + 1 - 1208 - sextile_years_since_1208;
            let days_since_1208 = sextile_years_since_1208 * 366 + standard_years_since_1208 * 365;
            get_year_start(1208) + days_since_1208 * REPUBLICAN_SECONDS_PER_DAY
        } else {
            let sextile_years_since_m210 = -(republican_year0 + 210) / 4;
            let standard_years_since_m210 = -(republican_year0 + 210) - sextile_years_since_m210;
            let days_since_m210 = sextile_years_since_m210 * 366 + standard_years_since_m210 * 365;
            get_year_start(-209) - (days_since_m210 + 366) * REPUBLICAN_SECONDS_PER_DAY
        }
    })
}

/// Returns the number of days in a year: 365, or 366 for a sextile year.
///
/// Years are numbered from 1: year 1 follows year -1. Year 0 does not exist.
///
/// # Panics
///
/// Panics if the year is 0.
pub fn get_day_count(republican_year: i64) -> i64 {
    get_day_count0(republican_year0(republican_year))
}

/// Returns the number of days in a year counted from 0: 365, or 366 for a sextile year.
///
/// This function builds no timestamp, so it cannot overflow for any year.
///
/// Inside the table of equinoxes, the length comes from the first days of the year and of the next year.
/// Both years must be in the table.
/// Outside the table, the year is sextile if its remainder modulo 4 is 2.
/// This is the rule of the fallback in [`get_year_start0`].
/// The last year of the table follows this rule too, because it has no next year in the table.
pub(crate) fn get_day_count0(republican_year0: i64) -> i64 {
    let in_table = table_index(republican_year0)
        .filter(|index| index + 1 < TIMESTAMPS.len())
        .map(|index| {
            (year_start_in_table(index + 1) - year_start_in_table(index))
                / REPUBLICAN_SECONDS_PER_DAY
        });
    match in_table {
        Some(day_count) => day_count,
        None if republican_year0.rem_euclid(4) == 2 => 366,
        None => 365,
    }
}

const AVERAGE_SECONDS_PER_YEAR: i64 =
    (4 * 365 * REPUBLICAN_SECONDS_PER_DAY + REPUBLICAN_SECONDS_PER_DAY) / 4;

pub fn ts_to_year0(ts: i64) -> i64 {
    let estimated = ts / AVERAGE_SECONDS_PER_YEAR;
    if estimated.abs() > 100_000 {
        return estimated;
    }

    let mut year0 = estimated;
    loop {
        let year_start = get_year_start0(year0);
        if year_start > ts {
            // If the predicted year starts after the timestamp
            year0 -= 1;
            continue;
        }
        if year_start + get_day_count0(year0) * REPUBLICAN_SECONDS_PER_DAY <= ts {
            // If the predicted year ends before the timestamp
            year0 += 1;
            continue;
        }
        return year0;
    }
}

pub fn ts_to_year(ts: i64) -> i64 {
    let year0 = ts_to_year0(ts);
    if year0 >= 0 {
        year0 + 1
    } else {
        year0
    }
}

#[test]
#[should_panic(expected = "year cannot be 0")]
fn test_year_start_year_zero() {
    get_year_start(0);
}

#[test]
#[should_panic(expected = "year cannot be 0")]
fn test_day_count_year_zero() {
    get_day_count(0);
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

#[test]
fn test_table_index() {
    let last_index = TIMESTAMPS.len() - 1;
    assert_eq!(table_index(-210), None);
    assert_eq!(table_index(-209), Some(0));
    assert_eq!(table_index(last_index as i64 - 209), Some(last_index));
    assert_eq!(table_index(last_index as i64 - 208), None);
    assert_eq!(table_index(i64::MIN), None);
    assert_eq!(table_index(i64::MAX), None);
    assert_eq!(table_index(i64::MAX - 208), None);
}

#[test]
fn test_table_index_of_a_year_that_aliases_on_a_32_bit_target() {
    // The index of this year is 2^32 + 1416. A cast to a 32-bit `usize` gives 1416.
    // Entry 1416 is the last entry of the table.
    let year0 = (1_i64 << 32) + 1416 - 209;
    assert_eq!(year0, 4_294_968_503);
    assert_eq!(table_index(year0), None);
    assert_eq!(try_year_starts0(year0), None);
    assert_eq!(table_index(year0 - (1_i64 << 32)), Some(1416));
}

/// Returns the day count that the timestamps of two consecutive years give.
#[cfg(test)]
fn day_count_from_timestamps(republican_year0: i64) -> i64 {
    (get_year_start0(republican_year0 + 1) - get_year_start0(republican_year0))
        / REPUBLICAN_SECONDS_PER_DAY
}

#[test]
fn test_day_count_equals_the_difference_of_year_starts() {
    for year0 in -100_000..=100_000 {
        assert_eq!(
            get_day_count0(year0),
            day_count_from_timestamps(year0),
            "year0 {year0}"
        );
    }
    // The edges of the table of equinoxes.
    let first_year0 = -209;
    let last_year0 = TIMESTAMPS.len() as i64 - 210;
    for year0 in (first_year0 - 10..=first_year0 + 10).chain(last_year0 - 10..=last_year0 + 10) {
        assert_eq!(
            get_day_count0(year0),
            day_count_from_timestamps(year0),
            "year0 {year0}"
        );
    }
}

#[test]
fn test_day_count_outside_the_table_follows_the_sextile_rule() {
    // A year is sextile if its year0 has the remainder 2 modulo 4.
    for year0 in (0..5).map(|offset| i64::MIN + offset) {
        let expected = if year0.rem_euclid(4) == 2 { 366 } else { 365 };
        assert_eq!(get_day_count0(year0), expected, "year0 {year0}");
    }
    for year0 in (0..5).map(|offset| i64::MAX - offset) {
        let expected = if year0.rem_euclid(4) == 2 { 366 } else { 365 };
        assert_eq!(get_day_count0(year0), expected, "year0 {year0}");
    }
    assert_eq!(get_day_count0(i64::MAX), 365); // i64::MAX is 3 modulo 4.
    assert_eq!(get_day_count0(i64::MAX - 1), 366);
    assert_eq!(get_day_count0(i64::MIN), 365); // i64::MIN is 0 modulo 4.
    assert_eq!(get_day_count0(i64::MIN + 2), 366);
}

#[test]
fn test_day_count_of_a_year_that_aliases_on_a_32_bit_target() {
    // The index of these years in the table is 2^32 + 1415 and 2^32 + 1416.
    // On a 32-bit target, a cast to `usize` before the check gives the two last entries.
    // These years are outside the table. They follow the rule of the fallback.
    assert_eq!(get_day_count0(4_294_968_502), 366); // 2 modulo 4
    assert_eq!(get_day_count0(4_294_968_503), 365); // 3 modulo 4
}
