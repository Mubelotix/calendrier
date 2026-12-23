/// Sources:
/// https://www.imcce.fr/newsletter/docs/Equinoxe_automne_1583_2999.pdf
/// https://fr.wikisource.org/wiki/D%C3%A9cret_de_la_Convention_nationale_portant_sur_la_cr%C3%A9ation_du_calendrier_r%C3%A9publicain
/// https://fr.wikipedia.org/wiki/Heure_en_France#:~:text=9%20minutes%20et%2020%2C921
pub(crate) const REPUBLICAN_EPOCH_GREGORIAN_SECONDS: i64 = -5594227200;
pub(crate) const OFFSET_GREGORIAN_SECONDS: i64 = 9*60+21;
pub(crate) const REPUBLICAN_SECONDS_PER_DAY: i64 = 100000;
pub(crate) const GREGORIAN_SECONDS_PER_DAY: i64 = 86400;

/// It is necessary to have a different timestamp than UNIX systems as seconds are different in the Republican Calendar.
/// Indeed, there are 86400 seconds in a day in the Gregorian Calendar, but 100000 seconds in a day in the Republican Calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Timestamp {
    /// The number of seconds since the beginning of the Republican Calendar.
    pub seconds: i64,
}

/// Divides and rounds to the nearest integer.
/// Ties round toward positive infinity.
/// The result does not depend on the sign of the numerator.
/// The denominator must be positive.
fn divide_rounding_to_nearest(numerator: i128, denominator: i128) -> i128 {
    (2 * numerator + denominator).div_euclid(2 * denominator)
}

fn saturate_to_i64(value: i128) -> i64 {
    value.clamp(i64::MIN as i128, i64::MAX as i128) as i64
}

impl Timestamp {
    /// Converts a unix timestamp to a Republican timestamp.
    ///
    /// A Republican second lasts 0.864 Gregorian seconds. The conversion multiplies by 100000 / 86400
    /// and rounds to the nearest Republican second. Ties round toward positive infinity.
    /// The rounding rule does not depend on the sign of the value.
    ///
    /// Every Gregorian second maps to a different Republican second, so this function never loses information.
    /// `Timestamp::from_unix(unix).to_unix() == unix` holds for every unix timestamp
    /// in the supported range, unless the `solar` feature is enabled. With the `solar` feature, the round trip
    /// stays within 1 second, because the equation of time is a floating point value.
    ///
    /// The reverse is not true: 100000 Republican seconds share 86400 Gregorian seconds,
    /// so some Republican timestamps are never returned by this function.
    ///
    /// The computation uses 128 bit integers. The result saturates to `i64::MIN` and `i64::MAX`
    /// instead of overflowing. The round trip is exact while the result does not saturate,
    /// which means for unix timestamps between about -7.9e18 and 7.9e18.
    /// With the `solar` feature, the astronomical computation limits the supported range.
    /// The tests cover the years 1792 to 2100 only.
    pub fn from_unix(unix_timestamp: i64) -> Self {
        // Floor after adding one half rounds to nearest, whatever the sign.
        #[cfg(feature = "solar")]
        let unix_timestamp = (crate::get_solar_unix_timestamp(unix_timestamp) + 0.5).floor() as i64;

        let gregorian_seconds = unix_timestamp as i128 - REPUBLICAN_EPOCH_GREGORIAN_SECONDS as i128
            + OFFSET_GREGORIAN_SECONDS as i128;
        let republican_seconds = divide_rounding_to_nearest(
            gregorian_seconds * REPUBLICAN_SECONDS_PER_DAY as i128,
            GREGORIAN_SECONDS_PER_DAY as i128,
        );

        Self {
            seconds: saturate_to_i64(republican_seconds),
        }
    }

    /// Converts a Republican timestamp to a unix timestamp.
    ///
    /// The conversion multiplies by 86400 / 100000 and rounds to the nearest Gregorian second.
    /// Ties round toward positive infinity. The rounding rule does not depend on the sign of the value.
    /// Ties never happen in practice, because 86400 / 100000 = 108 / 125 has no half fraction
    /// for an integer input.
    ///
    /// Several Republican seconds can map to the same unix timestamp, so this function loses information.
    /// `Timestamp::from_unix(unix).to_unix() == unix` holds, but
    /// `Timestamp::from_unix(timestamp.to_unix()) == timestamp` does not hold in general.
    /// Two consecutive Republican seconds map to the same unix timestamp or to consecutive unix timestamps.
    ///
    /// The computation uses 128 bit integers. The result saturates to `i64::MIN` and `i64::MAX`
    /// instead of overflowing. See [`Timestamp::from_unix`] for the supported range and the effect of the
    /// `solar` feature.
    pub fn to_unix(&self) -> i64 {
        let gregorian_seconds = divide_rounding_to_nearest(
            self.seconds as i128 * GREGORIAN_SECONDS_PER_DAY as i128,
            REPUBLICAN_SECONDS_PER_DAY as i128,
        ) + REPUBLICAN_EPOCH_GREGORIAN_SECONDS as i128
            - OFFSET_GREGORIAN_SECONDS as i128;
        let gregorian_seconds = saturate_to_i64(gregorian_seconds);

        #[cfg(feature = "solar")]
        let gregorian_seconds = crate::get_unix_from_solar_timestamp(gregorian_seconds as f64);

        gregorian_seconds
    }
}

#[cfg(test)]
mod tests {
    use crate::DateTime;

    use super::*;
    use chrono::TimeZone;

    #[test]
    #[cfg(feature = "solar")]
    fn test_time_offset() {
        // Makes sure that 09:00:30 UT1 = 09:18:30 Gregorian Time With Old Paris Time Zone
        let date3 = chrono::Utc
            .with_ymd_and_hms(1792, 9, 22, 9, 0, 30)
            .single()
            .unwrap();
        let ts3 = Timestamp::from_unix(date3.timestamp());
        let date4 = DateTime::from_ymd(1, 1, 1)
            + chrono::Duration::hours(9)
            + chrono::Duration::minutes(18)
            + chrono::Duration::seconds(30);
        let ts4 = date4.timestamp();
        assert!((ts3.seconds - ts4.seconds).abs() <= 90, "Mismatch should be less than 90s");

        // Makes sure that 14:55:19 UT1 = 15:11:38 Gregorian Time With Old Paris Time Zone
        let date5 = chrono::Utc
            .with_ymd_and_hms(1792, 9, 22, 14, 55, 19)
            .single()
            .unwrap();
        let ts5 = Timestamp::from_unix(date5.timestamp());
        let date6 = DateTime::from_ymd(1, 1, 1)
            + chrono::Duration::hours(15)
            + chrono::Duration::minutes(11)
            + chrono::Duration::seconds(38);
        let ts6 = date6.timestamp();
        assert!((ts5.seconds - ts6.seconds).abs() <= 90, "Mismatch should be less than 90s");

        // Make sure their signs differ (otherwise it would mean we can improve)
        assert!(
            (ts3.seconds - ts4.seconds) * (ts5.seconds - ts6.seconds) < 0,
            "The mismatches should have different signs"
        );
    }

    /// Unix timestamp of the Republican epoch in mean time.
    /// The epoch is 9 minutes and 21 seconds before the Gregorian date given by the decree.
    #[cfg(not(feature = "solar"))]
    const EPOCH_UNIX_MEAN_TIME: i64 = REPUBLICAN_EPOCH_GREGORIAN_SECONDS - OFFSET_GREGORIAN_SECONDS;

    /// Returns unix timestamps around the epoch, around unix 0 and over the whole supported calendar range.
    #[cfg(not(feature = "solar"))]
    fn sample_unix_timestamps() -> Vec<i64> {
        let mut samples: Vec<i64> = Vec::new();
        samples.extend((-5000..=5000).map(|offset| EPOCH_UNIX_MEAN_TIME + offset));
        samples.extend(-5000..=5000);
        samples.extend((-6_000_000_000i64..=4_000_000_000).step_by(86_413));
        samples
    }

    #[test]
    #[cfg(not(feature = "solar"))]
    fn gregorian_round_trip_is_exact() {
        for unix in sample_unix_timestamps() {
            let round_trip = Timestamp::from_unix(unix).to_unix();
            assert_eq!(round_trip, unix, "Round trip failed for unix timestamp {unix}");
        }
    }

    #[test]
    #[cfg(not(feature = "solar"))]
    fn epoch_value_is_exact() {
        assert_eq!(Timestamp { seconds: 0 }.to_unix(), EPOCH_UNIX_MEAN_TIME);
        assert_eq!(Timestamp::from_unix(EPOCH_UNIX_MEAN_TIME).seconds, 0);
    }

    #[test]
    #[cfg(not(feature = "solar"))]
    fn no_dead_zone_at_epoch() {
        let unix_values: Vec<i64> = (-1..=1)
            .map(|seconds| Timestamp { seconds }.to_unix())
            .collect();
        assert!(
            unix_values[0] < unix_values[1] && unix_values[1] < unix_values[2],
            "Republican seconds -1, 0 and 1 must map to different unix timestamps, got {unix_values:?}"
        );
    }

    #[test]
    #[cfg(not(feature = "solar"))]
    fn republican_to_unix_is_symmetric_around_epoch() {
        for seconds in 1..=1000 {
            let before = EPOCH_UNIX_MEAN_TIME - Timestamp { seconds: -seconds }.to_unix();
            let after = Timestamp { seconds }.to_unix() - EPOCH_UNIX_MEAN_TIME;
            assert_eq!(before, after, "Asymmetric conversion for {seconds} seconds");
        }
    }

    /// A Republican second is shorter than a Gregorian second.
    /// Two consecutive Republican seconds differ by 0 or 1 Gregorian second.
    #[test]
    fn republican_to_unix_is_monotonic() {
        // The solar computation is slow, so the solar test uses fewer samples.
        #[cfg(not(feature = "solar"))]
        let step = 99_991;
        #[cfg(feature = "solar")]
        let step = 3_999_991;
        for seconds in (-1000..=1000).chain((-6_000_000_000i64..=6_000_000_000).step_by(step)) {
            let current = Timestamp { seconds }.to_unix();
            let next = Timestamp { seconds: seconds + 1 }.to_unix();
            #[cfg(not(feature = "solar"))]
            assert!(
                (0..=1).contains(&(next - current)),
                "Step from {seconds} must be 0 or 1 second, got {}",
                next - current
            );
            #[cfg(feature = "solar")]
            assert!(
                (-1..=2).contains(&(next - current)),
                "Step from {seconds} must be close to 0 or 1 second, got {}",
                next - current
            );
        }
    }

    #[test]
    #[cfg(not(feature = "solar"))]
    fn unix_to_republican_is_strictly_increasing() {
        for unix in sample_unix_timestamps() {
            let current = Timestamp::from_unix(unix);
            let next = Timestamp::from_unix(unix + 1);
            assert!(
                next > current,
                "Timestamp for unix {} must be larger than for unix {unix}",
                unix + 1
            );
        }
    }

    #[test]
    #[cfg(feature = "solar")]
    fn unix_to_republican_is_non_decreasing_in_solar_time() {
        let mut unix = -5_600_000_000i64;
        while unix < 4_000_000_000 {
            let current = Timestamp::from_unix(unix);
            let next = Timestamp::from_unix(unix + 1);
            assert!(next >= current, "Timestamp decreases at unix {unix}");
            unix += 9_999_991;
        }
        for unix in -300..300 {
            let current = Timestamp::from_unix(unix);
            let next = Timestamp::from_unix(unix + 1);
            assert!(next >= current, "Timestamp decreases at unix {unix}");
        }
    }

    /// Solar conversion uses floating point values and a numerical inverse.
    /// A round trip stays within 1 second.
    #[test]
    #[cfg(feature = "solar")]
    fn gregorian_round_trip_stays_close_in_solar_time() {
        let mut samples: Vec<i64> = (-200..=200).collect();
        samples.extend((-5_600_000_000i64..=4_000_000_000).step_by(9_999_991));
        for unix in samples {
            let round_trip = Timestamp::from_unix(unix).to_unix();
            assert!(
                (round_trip - unix).abs() <= 1,
                "Round trip moved unix timestamp {unix} to {round_trip}"
            );
        }
    }

    #[test]
    #[cfg(all(feature = "chrono", not(feature = "solar")))]
    fn midnight_round_trip_through_chrono() {
        let mut day = chrono::NaiveDate::from_ymd_opt(1792, 9, 22).unwrap();
        // Weekly steps over about 300 years, across both signs of unix time.
        for _ in 0..15_600 {
            let midnight = day.and_hms_opt(0, 0, 0).unwrap();
            let republican: DateTime = midnight.try_into().unwrap();
            let back: chrono::NaiveDateTime = republican.try_into().unwrap();
            assert_eq!(back, midnight, "Midnight round trip failed for {day}");
            day += chrono::Duration::days(7);
        }
    }

    #[test]
    #[cfg(not(feature = "solar"))]
    fn extreme_values_do_not_overflow() {
        assert_eq!(Timestamp::from_unix(i64::MAX).seconds, i64::MAX);
        assert_eq!(Timestamp::from_unix(i64::MIN).seconds, i64::MIN);
        assert!(Timestamp { seconds: i64::MAX }.to_unix() > 0);
        assert!(Timestamp { seconds: i64::MIN }.to_unix() < 0);
    }

    #[test]
    fn hour_converter() {
        let hours = vec![
            (8, 0, 0),
            (9, 45, 0),
            (11, 30, 0),
            (13, 15, 0),
            (15, 0, 0),
            (16, 45, 0),
            (18, 30, 0),
        ];
        for hour in hours {
            let date: chrono::NaiveDateTime = chrono::NaiveDate::from_ymd_opt(1, 1, 1)
                .expect("Incorrect date")
                .and_hms_opt(hour.0, hour.1, hour.2)
                .expect("Incorrect time");
            let republican: DateTime = date.try_into().unwrap();
            println!(
                "{}h{} {}s -> {}h{} {}s",
                hour.0,
                hour.1,
                hour.2,
                republican.hour(),
                republican.minute(),
                republican.second()
            );
        }
    }
}
