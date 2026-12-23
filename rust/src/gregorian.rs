use crate::*;

/// Number of days from 0000-03-01 to 1792-09-22, the first day of the Republic.
const REPUBLICAN_EPOCH_DAY: i64 = 654_720;

/// Number of days in 400 Gregorian years. The calendar repeats after this period.
const DAYS_PER_400_YEARS: i64 = 146_097;

/// A round number below the range of a [`Timestamp`], which is about 252,500,000,000 years.
const MAX_GREGORIAN_YEAR: i64 = 250_000_000_000;

fn days_in_gregorian_month(year: i64, month: i64) -> i64 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl Date {
    /// Converts a day of the Gregorian calendar.
    ///
    /// This function works with whole days, so the result depends neither on a time zone nor on the `solar` feature.
    /// Give the local date of the user: a Republican day then starts at the local midnight, as the Convention
    /// did in Paris.
    ///
    /// Dates before the introduction of the Gregorian calendar use its rules too. Year 0 is the year before year 1.
    ///
    /// Returns `None` if the date does not exist, or if the year is not in ±250,000,000,000.
    ///
    /// ```
    /// use calendrier::Date;
    ///
    /// assert_eq!(Date::from_gregorian(1792, 9, 22), Some(Date::from_ymd(1, 1, 1)));
    /// assert_eq!(Date::from_gregorian(1794, 7, 27), Some(Date::from_ymd(2, 11, 9))); // 9 Thermidor
    /// assert_eq!(Date::from_gregorian(2023, 2, 29), None);
    /// ```
    pub fn from_gregorian(year: i64, month: i64, day: i64) -> Option<Self> {
        if !(-MAX_GREGORIAN_YEAR..=MAX_GREGORIAN_YEAR).contains(&year)
            || !(1..=12).contains(&month)
            || !(1..=days_in_gregorian_month(year, month)).contains(&day)
        {
            return None;
        }

        // Years that start in March have the leap day at the end.
        let march_month0 = (month + 9) % 12;
        let march_year = if month <= 2 { year - 1 } else { year };
        let day_of_year = (153 * march_month0 + 2) / 5 + day - 1;
        let days = 365 * march_year + march_year.div_euclid(4) - march_year.div_euclid(100)
            + march_year.div_euclid(400)
            + day_of_year;

        Some(Self::from_timestamp(Timestamp {
            seconds: (days - REPUBLICAN_EPOCH_DAY) * SECONDS_PER_DAY,
        }))
    }

    /// Converts to a day of the Gregorian calendar: year, month and day, counted from 1.
    ///
    /// This is the inverse of [`Date::from_gregorian`].
    ///
    /// # Panics
    ///
    /// May panic if the year is too large for a [`Timestamp`], as [`Date::timestamp`] does.
    ///
    /// ```
    /// use calendrier::Date;
    ///
    /// assert_eq!(Date::from_ymd(8, 2, 18).to_gregorian(), (1799, 11, 9)); // 18 Brumaire
    /// ```
    pub fn to_gregorian(&self) -> (i64, i64, i64) {
        let days = self.timestamp().seconds.div_euclid(SECONDS_PER_DAY) + REPUBLICAN_EPOCH_DAY;
        let period = days.div_euclid(DAYS_PER_400_YEARS);
        let day_of_period = days.rem_euclid(DAYS_PER_400_YEARS);
        let year_of_period = (day_of_period - day_of_period / 1_460 + day_of_period / 36_524
            - day_of_period / 146_096)
            / 365;
        let day_of_year =
            day_of_period - (365 * year_of_period + year_of_period / 4 - year_of_period / 100);
        let march_month0 = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * march_month0 + 2) / 5 + 1;
        let month = (march_month0 + 2) % 12 + 1;
        let year = period * 400 + year_of_period + i64::from(month <= 2);
        (year, month, day)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_days() {
        for (republican, gregorian) in [
            ((1, 1, 1), (1792, 9, 22)),
            ((2, 11, 9), (1794, 7, 27)),
            ((8, 2, 18), (1799, 11, 9)),
            ((-1, 13, 5), (1792, 9, 21)),
        ] {
            let (year, month, day) = republican;
            let date = Date::from_ymd(year, month, day);
            assert_eq!(date.to_gregorian(), gregorian);
            let (year, month, day) = gregorian;
            assert_eq!(Date::from_gregorian(year, month, day), Some(date));
        }
    }

    #[test]
    fn every_gregorian_day_gives_the_next_republican_day() {
        // The days follow each other without a gap, and `known_days` gives the first day of
        // the Republic. This fixes all the days, so the first one does not need a literal.
        let mut expected = Date::from_gregorian(1583, 1, 1).unwrap();
        for year in 1583..=3000 {
            for month in 1..=12 {
                for day in 1..=31 {
                    let date = Date::from_gregorian(year, month, day);
                    if day > days_in_gregorian_month(year, month) {
                        assert_eq!(date, None);
                        continue;
                    }
                    assert_eq!(date.as_ref(), Some(&expected));
                    assert_eq!(expected.to_gregorian(), (year, month, day));
                    expected = next_day(&expected);
                }
            }
        }
    }

    fn next_day(date: &Date) -> Date {
        let (year, month, day) = (date.year(), date.num_month(), date.day());
        let days = if month == 13 {
            get_day_count(year) - 360
        } else {
            30
        };
        if day < days {
            Date::from_ymd(year, month, day + 1)
        } else if month < 13 {
            Date::from_ymd(year, month + 1, 1)
        } else if year == -1 {
            // Year 0 does not exist.
            Date::from_ymd(1, 1, 1)
        } else {
            Date::from_ymd(year + 1, 1, 1)
        }
    }

    #[test]
    #[cfg(feature = "chrono")]
    fn valid_dates_are_the_dates_of_chrono() {
        for year in [-400, -5, -4, -1, 0, 1, 4, 100, 1600, 1900, 2000, 2023, 2024] {
            for month in 0..=13 {
                for day in 0..=32 {
                    assert_eq!(
                        Date::from_gregorian(year, month, day).is_some(),
                        chrono::NaiveDate::from_ymd_opt(year as i32, month as u32, day as u32)
                            .is_some(),
                        "{year}-{month}-{day}"
                    );
                }
            }
        }
    }

    #[test]
    fn dates_that_do_not_exist() {
        for (year, month, day) in [
            (2024, 0, 1),
            (2024, 13, 1),
            (2024, 1, 0),
            (2024, 4, 31),
            (1900, 2, 29),
            (i64::MAX, 1, 1),
            (i64::MIN, 1, 1),
            (2024, i64::MAX, 1),
            (2024, 1, i64::MIN),
        ] {
            assert_eq!(Date::from_gregorian(year, month, day), None);
        }
    }
}
