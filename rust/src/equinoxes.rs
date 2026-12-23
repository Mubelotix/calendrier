include!(concat!(env!("OUT_DIR"), "/equinoxes.rs"));

use crate::years::try_republican_year0;

/// Returns the timestamp of the autumn equinox that starts a year.
///
/// Returns `None` if the year is 0, because year 0 does not exist,
/// or if the year is not in [-209, 1208], because the table of equinoxes does not cover it.
pub const fn try_get_equinox(republican_year: i64) -> Option<i64> {
    let republican_year0 = match try_republican_year0(republican_year) {
        Some(republican_year0) => republican_year0,
        None => return None,
    };

    // The first entry of the table is year0 -209.
    // Compare the year before the addition, to avoid an overflow.
    let last_year0 = TIMESTAMPS.len() as i64 - 210;
    if republican_year0 < -209 || republican_year0 > last_year0 {
        None
    } else {
        Some(TIMESTAMPS[(republican_year0 + 209) as usize])
    }
}

/// Returns the timestamp of the autumn equinox that starts a year.
///
/// # Panics
///
/// Panics if the year is 0, or if the year is not in [-209, 1208].
/// Use [`try_get_equinox`] to get `None` instead of a panic.
pub const fn get_equinox(republican_year: i64) -> i64 {
    match try_get_equinox(republican_year) {
        Some(timestamp) => timestamp,
        None => panic!("year must be in [-209, 1208] and cannot be 0"),
    }
}

#[test]
fn test_equinoxes() {
    assert!((0..100_000).contains(&get_equinox(1)));
}

#[test]
fn test_try_get_equinox() {
    assert_eq!(Some(get_equinox(1)), try_get_equinox(1));
    assert_eq!(None, try_get_equinox(0));
    assert!(try_get_equinox(-209).is_some());
    assert_eq!(None, try_get_equinox(-210));
    assert!(try_get_equinox(1208).is_some());
    assert_eq!(None, try_get_equinox(1209));
    assert_eq!(None, try_get_equinox(i64::MAX));
    assert_eq!(None, try_get_equinox(i64::MIN));
}

#[test]
fn test_get_equinox_range() {
    assert_eq!(TIMESTAMPS[0], get_equinox(-209));
    assert_eq!(TIMESTAMPS[TIMESTAMPS.len() - 1], get_equinox(1208));
}

#[test]
#[should_panic(expected = "year must be in [-209, 1208] and cannot be 0")]
fn test_get_equinox_year_zero() {
    get_equinox(0);
}

#[test]
#[should_panic(expected = "year must be in [-209, 1208] and cannot be 0")]
fn test_get_equinox_below_range() {
    get_equinox(-210);
}

#[test]
#[should_panic(expected = "year must be in [-209, 1208] and cannot be 0")]
fn test_get_equinox_above_range() {
    get_equinox(1209);
}
