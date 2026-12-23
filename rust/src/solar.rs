use crate::equation_of_time::equation_of_time;

const UNIX_EPOCH_JD: f64 = 2440587.5;

/// Returns `x` to the power `n`. `f64::powi` is not available in `core`.
fn powi(x: f64, n: i32) -> f64 {
    (0..n).fold(1.0, |product, _| product * x)
}

// See https://eclipse.gsfc.nasa.gov/SEcat5/deltatpoly.html
pub fn delta_t(month: usize, year: isize) -> f64 {
    let y = year as f64 + (month as f64 - 0.5) / 12.0;

    match y {
        ..-500.0 => {
            let u = (y - 1820.0) / 100.0;
            -20.0 + 32.0 * powi(u, 2)
        },
        -500.0..500.0 => {
            let u = y / 100.0;
            10583.6 - 1014.41 * u + 33.78311 * u * u - 5.952053 * powi(u, 3) - 0.1798452 * powi(u, 4) + 0.022174192 * powi(u, 5) + 0.0090316521 * powi(u, 6)
        },
        500.0..1600.0 => {
            let u = (y - 1000.0) / 100.0;
            1574.2 - 556.01 * u + 71.23472 * powi(u, 2) + 0.319781 * powi(u, 3) - 0.8503463 * powi(u, 4) - 0.005050998 * powi(u, 5) + 0.0083572073 * powi(u, 6)
        },
        1600.0..1700.0 => {
            let t = y - 1600.0;
            120.0 - 0.9808 * t - 0.01532 * powi(t, 2) + powi(t, 3) / 7129.0
        },
        1700.0..1800.0 => {
            let t = y - 1700.0;
            8.83 + 0.1603 * t - 0.0059285 * powi(t, 2) + 0.00013336 * powi(t, 3) - powi(t, 4) / 1174000.0
        },
        1800.0..1860.0 => {
            let t = y - 1800.0;
            13.72 - 0.332447 * t + 0.0068612 * powi(t, 2) + 0.0041116 * powi(t, 3) - 0.00037436 * powi(t, 4) + 0.0000121272 * powi(t, 5) - 0.0000001699 * powi(t, 6) + 0.000000000875 * powi(t, 7)
        },
        1860.0..1900.0 => {
            let t = y - 1860.0;
            7.62 + 0.5737 * t - 0.251754 * powi(t, 2) + 0.01680668 * powi(t, 3) -0.0004473624 * powi(t, 4) + powi(t, 5) / 233174.0
        },
        1900.0..1920.0 => {
            let t = y - 1900.0;
            -2.79 + 1.494119 * t - 0.0598939 * powi(t, 2) + 0.0061966 * powi(t, 3) - 0.000197 * powi(t, 4)
        },
        1920.0..1941.0 => {
            let t = y - 1920.0;
            21.20 + 0.84493*t - 0.076100 * powi(t, 2) + 0.0020936 * powi(t, 3)
        },
        1941.0..1961.0 => {
            let t = y - 1950.0;
            29.07 + 0.407*t - powi(t, 2) / 233.0 + powi(t, 3) / 2547.0
        },
        1961.0..1986.0 => {
            let t = y - 1975.0;
            45.45 + 1.067*t - powi(t, 2) / 260.0 - powi(t, 3) / 718.0
        },
        1986.0..2005.0 => {
            let t = y - 2000.0;
            63.86 + 0.3345 * t - 0.060374 * powi(t, 2) + 0.0017275 * powi(t, 3) + 0.000651814 * powi(t, 4) + 0.00002373599 * powi(t, 5)
        },
        2005.0..2050.0 => {
            let t = y - 2000.0;
            62.92 + 0.32217 * t + 0.005589 * powi(t, 2)
        }
        2050.0..2150.0 => {
            -20.0 + 32.0 * powi((y-1820.0)/100.0, 2) - 0.5628 * (2150.0 - y)
        },
        _ => {
            let u = (y - 1820.0) / 100.0;
            -20.0 + 32.0 * powi(u, 2)
        },
    }
}

/// Returns the Gregorian year and month (1 to 12) of a Unix timestamp.
/// The calendar is the proleptic Gregorian calendar.
/// The algorithm is `civil_from_days` from <https://howardhinnant.github.io/date_algorithms.html>.
fn year_month(unix_timestamp: i64) -> (isize, usize) {
    let days = unix_timestamp.div_euclid(86400) + 719468;
    let era = days.div_euclid(146097);
    let day_of_era = days.rem_euclid(146097);
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36524 - day_of_era / 146096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    // The months start in March, so that the leap day is the last day.
    let shifted_month = (5 * day_of_year + 2) / 153;
    let month = if shifted_month < 10 { shifted_month + 3 } else { shifted_month - 9 };
    let year = year_of_era + era * 400 + if month <= 2 { 1 } else { 0 };
    (year as isize, month as usize)
}

/// Converts a standard Unix timestamp (Mean Time) into a "Solar" Unix timestamp
/// (Apparent Time) by applying the Equation of Time correction.
///
/// The Unix timestamp is taken as UT1. `delta_t` gives TT - UT1.
pub fn get_solar_unix_timestamp(unix_timestamp: i64) -> f64 {
    let (year, month) = year_month(unix_timestamp);
    let jd_ut = UNIX_EPOCH_JD + unix_timestamp as f64 / 86400.0;
    unix_timestamp as f64 + equation_of_time(jd_ut, delta_t(month, year))
}

pub fn get_unix_from_solar_timestamp(solar_timestamp: f64) -> i64 {
    // Initial guess: assume EoT is zero, so Mean Time = Solar Time
    let mut estimate_unix_f64 = solar_timestamp;
    
    // Iteratively refine the estimate
    for _ in 0..3 {
        // Calculate what the solar time would be for our current estimate
        let solar_at_estimate = get_solar_unix_timestamp(estimate_unix_f64 as i64);
        
        // Calculate the error (difference)
        let error = solar_at_estimate - solar_timestamp;
        
        // Adjust the estimate to close the gap
        estimate_unix_f64 -= error;
    }

    libm::round(estimate_unix_f64) as i64
}

/// Returns the length of a solar second in SI seconds.
/// A value of 1.0001 means a solar second is slightly longer than an SI second.
pub fn get_solar_time_speed_ratio(unix_timestamp: i64, window: usize) -> f64 {
    // 1. Calculate the solar timestamp at the current second
    let t1 = get_solar_unix_timestamp(unix_timestamp);
    
    // 2. Calculate the solar timestamp exactly one second later
    let t2 = get_solar_unix_timestamp(unix_timestamp + window as i64);
    
    // 3. The difference is the "speed" or ratio
    // If solar time moved exactly with Unix time, this would be 1.0.
    (t2 - t1) / (window as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reverse_conversion() {
        let random_timestamps = [
            0, // Unix epoch
            1776724770, // Random timestamp in 2026
            -5364662400, // Random timestamp in 1800
            4102444800, // Random timestamp in 2100
        ];
        for timestamp in random_timestamps {
            let solar_timestamp = get_solar_unix_timestamp(timestamp);
            let converted_back = get_unix_from_solar_timestamp(solar_timestamp);
            assert!((converted_back - timestamp).abs() <= 1, "Conversion should be accurate within 2 seconds for timestamp {timestamp}, got {converted_back}");
        }
    }

    #[test]
    fn test_solar_time_speed_ratio() {
        use chrono::TimeZone;

        // Plot the values by pasting into sheets at C4 and computing C5=-C4*10000+10000
        // Compare with the reference: https://en.wikipedia.org/wiki/Equation_of_time#:~:text=Derivative%20of%20%E2%88%92%CE%94t
        let base = chrono::Utc.with_ymd_and_hms(2000, 3, 1, 0, 0, 0).single().unwrap();
        for i in 0..=365 {
            let date = base + chrono::Duration::days(i);
            let unix_timestamp = date.timestamp();
            let ratio = get_solar_time_speed_ratio(unix_timestamp, 3600);
            println!("{ratio:.7}");
        }
    }

    #[test]
    fn test_solar_speed_stability() {
        let unix_timestamp = 1776724768;

        for i in 0..500 {
            let ratio = get_solar_time_speed_ratio(unix_timestamp + i, 3600);
            assert!((ratio - 1.0001411).abs() < 0.0000001, "Solar speed ratio should be stable around 1.0001411 (found {ratio}) at timestamp {unix_timestamp} with offset {i}");
        }
    }

    #[test]
    fn test_year_month() {
        use chrono::Datelike;

        let mut unix_timestamp = -14_000_000_000; // 1526
        while unix_timestamp < 33_000_000_000 { // 3015
            let date = chrono::DateTime::from_timestamp(unix_timestamp, 0).unwrap();
            assert_eq!(year_month(unix_timestamp), (date.year() as isize, date.month() as usize), "{date}");
            unix_timestamp += 86400 * 13 + 3607;
        }
    }

    /// Compares the equation of time with the NOVAS reference table, from 1700 to 2290.
    #[test]
    fn test_novas_reference() {
        let mut count = 0;
        let mut maximum: f64 = 0.0;
        let mut sum_of_squares = 0.0;
        for line in include_str!("../data/novas_equation_of_time.csv").lines() {
            if line.starts_with('#') {
                continue;
            }
            let (unix_timestamp, novas) = line.split_once(',').unwrap();
            let unix_timestamp: i64 = unix_timestamp.parse().unwrap();
            let novas: f64 = novas.parse().unwrap();
            let difference = get_solar_unix_timestamp(unix_timestamp) - unix_timestamp as f64 - novas;
            count += 1;
            maximum = maximum.max(difference.abs());
            sum_of_squares += difference * difference;
        }
        let root_mean_square = (sum_of_squares / count as f64).sqrt();
        println!("{count} points, maximum difference {maximum:.3} s, root mean square difference {root_mean_square:.3} s");
        assert!(count > 3000);
        // The measured values are 0.118 s and 0.033 s. The limits keep a margin. For example, the
        // mean Sun in TT instead of UT gives 1.9 s near 2290 and fails the test.
        assert!(maximum < 0.25, "Maximum difference with NOVAS: {maximum} s");
        assert!(root_mean_square < 0.06, "Root mean square difference with NOVAS: {root_mean_square} s");
    }

    /// Checks the equation of time outside the range of NOVAS. For each year:
    ///
    /// - the equation of time stays between -15.5 and +17 minutes;
    /// - the maximum (+15.5 to +17 minutes) is between mid-October and mid-November (days 290 to 320 of the year);
    /// - the minimum (-15.5 to -12 minutes) is in February.
    ///
    /// The orbit of the Earth changes slowly, so the minimum is -15.1 minutes in 1583 and -12.3
    /// minutes in 2999. The NOVAS reference table shows the same trend from 1700 to 2290.
    #[test]
    fn test_outside_novas_range() {
        use chrono::{Datelike, TimeZone};

        for year in [1583, 1650, 2310, 2500, 2999] {
            let start = chrono::Utc.with_ymd_and_hms(year, 1, 1, 12, 0, 0).single().unwrap();
            let mut maximum = (f64::MIN, start);
            let mut minimum = (f64::MAX, start);
            for day in 0..365 {
                let date = start + chrono::Duration::days(day);
                let equation = get_solar_unix_timestamp(date.timestamp()) - date.timestamp() as f64;
                assert!((-15.5 * 60.0..17.0 * 60.0).contains(&equation), "{date}: {equation} s");
                if equation > maximum.0 {
                    maximum = (equation, date);
                }
                if equation < minimum.0 {
                    minimum = (equation, date);
                }
            }
            println!("{year}: maximum {:.0} s on {}, minimum {:.0} s on {}", maximum.0, maximum.1.date_naive(), minimum.0, minimum.1.date_naive());
            assert!((15.5 * 60.0..17.0 * 60.0).contains(&maximum.0), "{year}: maximum {} s", maximum.0);
            assert!((-15.5 * 60.0..-12.0 * 60.0).contains(&minimum.0), "{year}: minimum {} s", minimum.0);
            assert!(maximum.1.ordinal() >= 290 && maximum.1.ordinal() <= 320, "{year}: maximum on {}", maximum.1);
            assert!(minimum.1.month() == 2, "{year}: minimum on {}", minimum.1);
        }
    }
}
