use crate::validation::{InvalidDate, validate_month_day, validate_time};
use crate::years::try_republican_year0;
use crate::*;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DateTime {
    year0: i64,
    month0: i64,
    day0: i64,
    hour: i64,
    minute: i64,
    second: i64,
}

impl DateTime {
    pub fn from_timestamp(timestamp: Timestamp) -> Self {
        let year0 = ts_to_year0(timestamp.seconds);
        let seconds_in_year = timestamp.seconds - get_year_start0(year0);

        let month0 = seconds_in_year.div_euclid(SECONDS_PER_MONTH);
        let seconds_in_month = seconds_in_year.rem_euclid(SECONDS_PER_MONTH);

        let day0 = seconds_in_month.div_euclid(SECONDS_PER_DAY);
        let seconds_in_day = seconds_in_month.rem_euclid(SECONDS_PER_DAY);

        let hour = seconds_in_day.div_euclid(10000);
        let seconds_in_hour = seconds_in_day.rem_euclid(10000);

        let minute = seconds_in_hour.div_euclid(100);
        let second = seconds_in_hour.rem_euclid(100);

        Self {
            year0,
            month0,
            day0,
            hour,
            minute,
            second,
        }
    }

    /// Creates a date and time from a year, a month, a day, an hour, a minute and a second.
    /// The year, the month and the day are counted from 1.
    ///
    /// Year 1 follows year -1. Year 0 does not exist.
    /// The 13th month has 5 days, or 6 days in a sextile year.
    /// A day has 10 hours, an hour has 100 minutes and a minute has 100 seconds.
    ///
    /// # Panics
    ///
    /// Panics if:
    /// - year is 0,
    /// - month is not in [1, 13],
    /// - day is not in [1, 30] for months 1 to 12,
    /// - day is not in [1, 5] for month 13 of a year with 365 days,
    /// - day is not in [1, 6] for month 13 of a year with 366 days,
    /// - hour is not in [0, 9],
    /// - minute is not in [0, 99],
    /// - second is not in [0, 99].
    ///
    /// Use [`DateTime::try_from_ymd_hms`] to get `None` instead of a panic.
    #[track_caller]
    pub fn from_ymd_hms(
        year: i64,
        month: i64,
        day: i64,
        hour: i64,
        minute: i64,
        second: i64,
    ) -> Self {
        Self::checked_from_ymd_hms(year, month, day, hour, minute, second)
            .unwrap_or_else(|error| panic!("{error}"))
    }

    /// Creates a date and time from a year, a month, a day, an hour, a minute and a second.
    ///
    /// Returns `None` in the cases where [`DateTime::from_ymd_hms`] panics.
    pub fn try_from_ymd_hms(
        year: i64,
        month: i64,
        day: i64,
        hour: i64,
        minute: i64,
        second: i64,
    ) -> Option<Self> {
        Self::checked_from_ymd_hms(year, month, day, hour, minute, second).ok()
    }

    fn checked_from_ymd_hms(
        year: i64,
        month: i64,
        day: i64,
        hour: i64,
        minute: i64,
        second: i64,
    ) -> Result<Self, InvalidDate> {
        let year0 = try_republican_year0(year).ok_or(InvalidDate::YearZero)?;
        validate_month_day(year0, month, day, 1)?;
        validate_time(hour, minute, second)?;
        Ok(Self {
            year0,
            month0: month - 1,
            day0: day - 1,
            hour,
            minute,
            second,
        })
    }

    /// Creates a date and time from a year, a month, a day, an hour, a minute and a second.
    /// The year, the month and the day are counted from 0.
    ///
    /// Year0 0 is year 1, and year0 -1 is year -1.
    /// The month0 12 has 5 days, or 6 days in a sextile year.
    /// A day has 10 hours, an hour has 100 minutes and a minute has 100 seconds.
    ///
    /// # Panics
    ///
    /// Panics if:
    /// - month0 is not in [0, 12],
    /// - day0 is not in [0, 29] for months 0 to 11,
    /// - day0 is not in [0, 4] for month0 12 of a year with 365 days,
    /// - day0 is not in [0, 5] for month0 12 of a year with 366 days,
    /// - hour is not in [0, 9],
    /// - minute is not in [0, 99],
    /// - second is not in [0, 99].
    ///
    /// Use [`DateTime::try_from_ymd_hms0`] to get `None` instead of a panic.
    #[track_caller]
    pub fn from_ymd_hms0(
        year0: i64,
        month0: i64,
        day0: i64,
        hour: i64,
        minute: i64,
        second: i64,
    ) -> Self {
        Self::checked_from_ymd_hms0(year0, month0, day0, hour, minute, second)
            .unwrap_or_else(|error| panic!("{error}"))
    }

    /// Creates a date and time from a year, a month, a day, an hour, a minute and a second.
    /// The year, the month and the day are counted from 0.
    ///
    /// Returns `None` in the cases where [`DateTime::from_ymd_hms0`] panics.
    pub fn try_from_ymd_hms0(
        year0: i64,
        month0: i64,
        day0: i64,
        hour: i64,
        minute: i64,
        second: i64,
    ) -> Option<Self> {
        Self::checked_from_ymd_hms0(year0, month0, day0, hour, minute, second).ok()
    }

    fn checked_from_ymd_hms0(
        year0: i64,
        month0: i64,
        day0: i64,
        hour: i64,
        minute: i64,
        second: i64,
    ) -> Result<Self, InvalidDate> {
        validate_month_day(year0, month0, day0, 0)?;
        validate_time(hour, minute, second)?;
        Ok(Self {
            year0,
            month0,
            day0,
            hour,
            minute,
            second,
        })
    }

    /// Creates a date at the start of the day (hour, minute and second are 0).
    /// The year, the month and the day are counted from 1.
    ///
    /// # Panics
    ///
    /// Panics in the same cases as [`DateTime::from_ymd_hms`], for the year, the month and the day.
    /// Use [`DateTime::try_from_ymd`] to get `None` instead of a panic.
    #[track_caller]
    pub fn from_ymd(year: i64, month: i64, day: i64) -> Self {
        Self::from_ymd_hms(year, month, day, 0, 0, 0)
    }

    /// Creates a date at the start of the day (hour, minute and second are 0).
    /// The year, the month and the day are counted from 1.
    ///
    /// Returns `None` in the cases where [`DateTime::from_ymd`] panics.
    pub fn try_from_ymd(year: i64, month: i64, day: i64) -> Option<Self> {
        Self::try_from_ymd_hms(year, month, day, 0, 0, 0)
    }

    /// Creates a date at the start of the day (hour, minute and second are 0).
    /// The year, the month and the day are counted from 0.
    ///
    /// # Panics
    ///
    /// Panics in the same cases as [`DateTime::from_ymd_hms0`], for the month0 and the day0.
    /// Use [`DateTime::try_from_ymd0`] to get `None` instead of a panic.
    #[track_caller]
    pub fn from_ymd0(year0: i64, month0: i64, day0: i64) -> Self {
        Self::from_ymd_hms0(year0, month0, day0, 0, 0, 0)
    }

    /// Creates a date at the start of the day (hour, minute and second are 0).
    /// The year, the month and the day are counted from 0.
    ///
    /// Returns `None` in the cases where [`DateTime::from_ymd0`] panics.
    pub fn try_from_ymd0(year0: i64, month0: i64, day0: i64) -> Option<Self> {
        Self::try_from_ymd_hms0(year0, month0, day0, 0, 0, 0)
    }

    /// Returns the franciade number starting from 0.
    ///
    /// A franciade is defined as 4 years, the first franciade ending in year 3.
    /// It is *not* defined as a period of years ending with a sextile year.
    /// Not all franciades are `365*4+1` days long.
    pub fn franciade0(&self) -> i64 {
        if self.year0 >= 0 {
            (self.year0 + 1) / 4
        } else {
            (self.year0 - 2) / 4
        }
    }

    /// Returns the franciade number starting from 1.
    ///
    /// A franciade is defined as 4 years, the first franciade ending in year 3.
    /// It is *not* defined as a period of years ending with a sextile year.
    /// Not all franciades are `365*4+1` days long.
    pub fn franciade(&self) -> i64 {
        let franciade0 = self.franciade0();
        if franciade0 >= 0 {
            franciade0 + 1
        } else {
            franciade0
        }
    }

    /// Returns the year but starting from 0.
    pub fn year0(&self) -> i64 {
        self.year0
    }

    /// Returns the year but starting from 1.
    pub fn year(&self) -> i64 {
        if self.year0 >= 0 {
            self.year0 + 1
        } else {
            self.year0
        }
    }

    /// Returns the month but starting from 0.
    /// A 13th month of 5 or 6 days is added at the end of the year.
    pub fn num_month0(&self) -> i64 {
        self.month0
    }

    /// Returns the month, starting from 1.
    /// A 13th month of 5 or 6 days is added at the end of the year.
    pub fn num_month(&self) -> i64 {
        self.num_month0() + 1
    }

    /// Returns the month.
    pub fn month(&self) -> Month {
        Month::from_num0(self.month0)
    }

    /// Returns the day of the month but starting from 0.
    pub fn day0(&self) -> i64 {
        self.day0
    }

    /// Returns the day of the month, starting from 1.
    pub fn day(&self) -> i64 {
        self.day0() + 1
    }

    /// Returns the name of the day
    pub fn day_name(&self) -> &'static str {
        day_name(self.month(), self.day())
    }

    /// Returns the name of the day preceded by the appropriate article
    pub fn day_name_with_article(&self) -> &'static str {
        day_name_with_article(self.month(), self.day())
    }

    /// Returns the decade but starting from 0.
    pub fn decade0(&self) -> i64 {
        self.day0().div_euclid(DAYS_PER_DECADE)
    }

    /// Returns the decade, starting from 1.
    pub fn decade(&self) -> i64 {
        self.decade0() + 1
    }

    /// Returns the day of the decade, starting from 0.
    pub fn num_decade_day0(&self) -> i64 {
        self.day0().rem_euclid(DAYS_PER_DECADE)
    }

    /// Returns the day of the decade, starting from 1.
    pub fn num_decade_day(&self) -> i64 {
        self.num_decade_day0() + 1
    }

    pub fn decade_day(&self) -> Day {
        if self.month0 == 12 {
            Day::Sansculottide(SansculottideDay::from_num0(self.num_decade_day0()))
        } else {
            Day::Regular(RegularDay::from_num0(self.num_decade_day0()))
        }
    }

    pub fn hour(&self) -> i64 {
        self.hour
    }

    pub fn minute(&self) -> i64 {
        self.minute
    }

    pub fn second(&self) -> i64 {
        self.second
    }

    pub fn hms(&self) -> (i64, i64, i64) {
        (self.hour, self.minute, self.second)
    }

    /// Returns the timestamp
    pub fn timestamp(&self) -> Timestamp {
        Timestamp {
            seconds: get_year_start0(self.year0)
                + self.month0 * SECONDS_PER_MONTH
                + self.day0 * SECONDS_PER_DAY
                + self.hour * 10000
                + self.minute * 100
                + self.second,
        }
    }

    fn fmt_default(&self, f: &mut impl std::io::Write) -> std::io::Result<()> {
        write!(
            f,
            "{} {} {} {}",
            self.decade_day(),
            self.day(),
            self.month(),
            self.year(),
        )
    }

    fn fmt_traditional(&self, f: &mut impl std::io::Write) -> std::io::Result<()> {
        let mut remaining_years = self.year();
        let thousand_years = remaining_years.div_euclid(1000);
        remaining_years -= thousand_years * 1000;
        let thousand_years = "M".repeat(thousand_years as usize);
        let five_hundred_years = remaining_years.div_euclid(500);
        remaining_years -= five_hundred_years * 500;
        let five_hundred_years = match five_hundred_years {
            0 => "",
            1 => "D",
            _ => unreachable!(),
        };
        let hundred_years = remaining_years.div_euclid(100);
        remaining_years -= hundred_years * 100;
        let hundred_years = match hundred_years {
            0 => "",
            1 => "C",
            2 => "CC",
            3 => "CCC",
            4 => "CD",
            _ => unreachable!(),
        };
        let fifty_years = remaining_years.div_euclid(50);
        remaining_years -= fifty_years * 50;
        let fifty_years = match fifty_years {
            0 => "",
            1 => "L",
            _ => unreachable!(),
        };
        let ten_years = remaining_years.div_euclid(10);
        remaining_years -= ten_years * 10;
        let ten_years = match ten_years {
            0 => "",
            1 => "X",
            2 => "XX",
            3 => "XXX",
            4 => "XL",
            _ => unreachable!(),
        };
        let five_years = remaining_years.div_euclid(5);
        remaining_years -= five_years * 5;
        let five_years = match five_years {
            0 => "",
            1 => "V",
            _ => unreachable!(),
        };
        let one_year = remaining_years;
        let one_year = match one_year {
            0 => "",
            1 => "I",
            2 => "II",
            3 => "III",
            4 => "IV",
            _ => unreachable!(),
        };

        write!(
            f,
            "{} {} {} an {}{}{}{}{}{}{}",
            self.decade_day(),
            self.day(),
            self.month(),
            thousand_years,
            five_hundred_years,
            hundred_years,
            fifty_years,
            ten_years,
            five_years,
            one_year
        )
    }

    pub fn to_string_default(&self) -> String {
        let mut s = Vec::new();
        self.fmt_default(&mut s).unwrap();
        String::from_utf8(s).unwrap()
    }

    pub fn to_string_traditional(&self) -> String {
        let mut s = Vec::new();
        self.fmt_traditional(&mut s).unwrap();
        String::from_utf8(s).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SECONDS_PER_YEAR: i64 = 365 * SECONDS_PER_DAY;

    #[test]
    fn test_franciade() {
        let datetime = DateTime::from_timestamp(Timestamp { seconds: 0 });
        assert_eq!(datetime.franciade0(), 0);
        assert_eq!(datetime.franciade(), 1);
        
        let datetime = DateTime::from_timestamp(Timestamp { seconds: -400*SECONDS_PER_DAY });
        assert_eq!(datetime.franciade0(), -1);
        assert_eq!(datetime.franciade(), -1);

        let datetime = DateTime::from_timestamp(Timestamp {
            seconds: SECONDS_PER_YEAR * 5,
        });
        assert_eq!(datetime.franciade0(), 1);
        assert_eq!(datetime.franciade(), 2);
    }

    #[test]
    fn test_year() {
        let datetime = DateTime::from_timestamp(Timestamp { seconds: 0 });
        assert_eq!(datetime.year0(), 0);
        assert_eq!(datetime.year(), 1);

        let datetime = DateTime::from_timestamp(Timestamp { seconds: -1 });
        assert_eq!(datetime.year0(), -1);
        assert_eq!(datetime.year(), -1);

        let datetime = DateTime::from_timestamp(Timestamp {
            seconds: -SECONDS_PER_YEAR - SECONDS_PER_DAY - 1,
        });
        assert_eq!(datetime.year0(), -2);
        assert_eq!(datetime.year(), -2);
    }

    #[test]
    fn test_month() {
        let datetime = DateTime::from_timestamp(Timestamp { seconds: 0 });
        assert_eq!(datetime.num_month0(), 0);
        assert_eq!(datetime.month(), Month::Vendémiaire);

        let datetime = DateTime::from_timestamp(Timestamp { seconds: -1 });
        assert_eq!(datetime.num_month0(), 12);
        assert_eq!(datetime.month(), Month::Sansculotides);
    }

    #[test]
    fn test_day() {
        let datetime = DateTime::from_timestamp(Timestamp { seconds: 0 });
        assert_eq!(datetime.day0(), 0);
        assert_eq!(datetime.day(), 1);

        let datetime = DateTime::from_timestamp(Timestamp {
            seconds: get_year_start(4) - 1,
        });
        assert_eq!(datetime.day0(), 5); // Jour de la révolution
        assert_eq!(datetime.decade_day().name(), "Jour de la Révolution");
        assert_eq!(datetime.day(), 6);
    }

    #[test]
    fn test_fmt() {
        let datetime = DateTime::from_timestamp(Timestamp { seconds: 0 });
        assert_eq!(datetime.to_string_default(), "Primidi 1 Vendémiaire 1");
        assert_eq!(
            datetime.to_string_traditional(),
            "Primidi 1 Vendémiaire an I"
        );
    }

    // Year 1 has 365 days, so 5 complementary days. Year 3 is sextile: it has 366 days, so 6.

    #[test]
    fn test_last_complementary_day_of_a_year_with_365_days() {
        let datetime = DateTime::from_ymd_hms(1, 13, 5, 9, 99, 99);
        assert_eq!(datetime.day_name(), "Récompenses");
        assert_eq!(datetime.timestamp().seconds, get_year_start(2) - 1);
        assert_eq!(DateTime::from_timestamp(datetime.timestamp()), datetime);
        assert_eq!(
            DateTime::try_from_ymd_hms(1, 13, 5, 9, 99, 99),
            Some(datetime.clone())
        );
        assert_eq!(DateTime::from_ymd_hms0(0, 12, 4, 9, 99, 99), datetime);
        assert_eq!(
            DateTime::try_from_ymd(1, 13, 5),
            Some(DateTime::from_ymd(1, 13, 5))
        );
        assert_eq!(
            DateTime::try_from_ymd0(0, 12, 4),
            Some(DateTime::from_ymd0(0, 12, 4))
        );
    }

    #[test]
    fn test_last_complementary_day_of_a_sextile_year() {
        let datetime = DateTime::from_ymd_hms(3, 13, 6, 9, 99, 99);
        assert_eq!(datetime.day_name(), "Révolution");
        assert_eq!(datetime.timestamp().seconds, get_year_start(4) - 1);
        assert_eq!(DateTime::from_timestamp(datetime.timestamp()), datetime);
        assert_eq!(
            DateTime::try_from_ymd_hms(3, 13, 6, 9, 99, 99),
            Some(datetime.clone())
        );
        assert_eq!(DateTime::from_ymd_hms0(2, 12, 5, 9, 99, 99), datetime);
    }

    #[test]
    fn test_try_from_ymd_hms_rejects_invalid_input() {
        assert_eq!(DateTime::try_from_ymd_hms(0, 1, 1, 0, 0, 0), None);
        assert_eq!(DateTime::try_from_ymd_hms(1, 0, 1, 0, 0, 0), None);
        assert_eq!(DateTime::try_from_ymd_hms(1, 14, 1, 0, 0, 0), None);
        assert_eq!(DateTime::try_from_ymd_hms(1, 1, 0, 0, 0, 0), None);
        assert_eq!(DateTime::try_from_ymd_hms(1, 1, 31, 0, 0, 0), None);
        assert_eq!(DateTime::try_from_ymd_hms(1, 13, 6, 0, 0, 0), None);
        assert_eq!(DateTime::try_from_ymd_hms(1, 13, 30, 0, 0, 0), None);
        assert_eq!(DateTime::try_from_ymd_hms(3, 13, 7, 0, 0, 0), None);
        assert_eq!(DateTime::try_from_ymd_hms(1, 1, 1, -1, 0, 0), None);
        assert_eq!(DateTime::try_from_ymd_hms(1, 1, 1, 10, 0, 0), None);
        assert_eq!(DateTime::try_from_ymd_hms(1, 1, 1, 0, -1, 0), None);
        assert_eq!(DateTime::try_from_ymd_hms(1, 1, 1, 0, 100, 0), None);
        assert_eq!(DateTime::try_from_ymd_hms(1, 1, 1, 0, 0, -1), None);
        assert_eq!(DateTime::try_from_ymd_hms(1, 1, 1, 0, 0, 100), None);
        assert!(DateTime::try_from_ymd_hms(1, 1, 1, 9, 99, 99).is_some());
    }

    #[test]
    fn test_try_from_ymd_hms0_rejects_invalid_input() {
        assert_eq!(DateTime::try_from_ymd_hms0(0, -1, 0, 0, 0, 0), None);
        assert_eq!(DateTime::try_from_ymd_hms0(0, 13, 0, 0, 0, 0), None);
        assert_eq!(DateTime::try_from_ymd_hms0(0, 0, -1, 0, 0, 0), None);
        assert_eq!(DateTime::try_from_ymd_hms0(0, 0, 30, 0, 0, 0), None);
        assert_eq!(DateTime::try_from_ymd_hms0(0, 12, 5, 0, 0, 0), None);
        assert_eq!(DateTime::try_from_ymd_hms0(2, 12, 6, 0, 0, 0), None);
        assert_eq!(DateTime::try_from_ymd_hms0(0, 0, 0, 10, 0, 0), None);
        assert_eq!(DateTime::try_from_ymd_hms0(0, 0, 0, 0, 100, 0), None);
        assert_eq!(DateTime::try_from_ymd_hms0(0, 0, 0, 0, 0, 100), None);
    }

    #[test]
    fn test_try_from_ymd_and_try_from_ymd0_reject_invalid_days() {
        assert_eq!(DateTime::try_from_ymd(0, 1, 1), None);
        assert_eq!(DateTime::try_from_ymd(1, 13, 6), None);
        assert_eq!(DateTime::try_from_ymd(3, 13, 7), None);
        assert_eq!(DateTime::try_from_ymd0(0, 12, 5), None);
        assert_eq!(DateTime::try_from_ymd0(2, 12, 6), None);
    }

    #[test]
    #[should_panic(expected = "year cannot be 0")]
    fn test_from_ymd_hms_year_zero() {
        DateTime::from_ymd_hms(0, 1, 1, 0, 0, 0);
    }

    #[test]
    #[should_panic(expected = "month must be in [1, 13]")]
    fn test_from_ymd_hms_month_fourteen() {
        DateTime::from_ymd_hms(1, 14, 1, 0, 0, 0);
    }

    #[test]
    #[should_panic(expected = "day must be in [1, 30] for month 1 of year 1")]
    fn test_from_ymd_hms_day_thirty_one() {
        DateTime::from_ymd_hms(1, 1, 31, 0, 0, 0);
    }

    #[test]
    #[should_panic(expected = "day must be in [1, 5] for month 13 of year 1")]
    fn test_from_ymd_hms_sixth_complementary_day_of_a_year_with_365_days() {
        DateTime::from_ymd_hms(1, 13, 6, 0, 0, 0);
    }

    #[test]
    #[should_panic(expected = "day must be in [1, 6] for month 13 of year 3")]
    fn test_from_ymd_hms_seventh_complementary_day_of_a_sextile_year() {
        DateTime::from_ymd_hms(3, 13, 7, 0, 0, 0);
    }

    #[test]
    #[should_panic(expected = "hour must be in [0, 9]")]
    fn test_from_ymd_hms_hour_ten() {
        DateTime::from_ymd_hms(1, 1, 1, 10, 0, 0);
    }

    #[test]
    #[should_panic(expected = "hour must be in [0, 9]")]
    fn test_from_ymd_hms_hour_negative() {
        DateTime::from_ymd_hms(1, 1, 1, -1, 0, 0);
    }

    #[test]
    #[should_panic(expected = "minute must be in [0, 99]")]
    fn test_from_ymd_hms_minute_one_hundred() {
        DateTime::from_ymd_hms(1, 1, 1, 0, 100, 0);
    }

    #[test]
    #[should_panic(expected = "second must be in [0, 99]")]
    fn test_from_ymd_hms_second_one_hundred() {
        DateTime::from_ymd_hms(1, 1, 1, 0, 0, 100);
    }

    #[test]
    #[should_panic(expected = "month0 must be in [0, 12]")]
    fn test_from_ymd_hms0_month0_thirteen() {
        DateTime::from_ymd_hms0(0, 13, 0, 0, 0, 0);
    }

    #[test]
    #[should_panic(expected = "day0 must be in [0, 4] for month0 12 of year0 0")]
    fn test_from_ymd_hms0_sixth_complementary_day_of_a_year_with_365_days() {
        DateTime::from_ymd_hms0(0, 12, 5, 0, 0, 0);
    }

    #[test]
    #[should_panic(expected = "day0 must be in [0, 5] for month0 12 of year0 2")]
    fn test_from_ymd_hms0_seventh_complementary_day_of_a_sextile_year() {
        DateTime::from_ymd_hms0(2, 12, 6, 0, 0, 0);
    }

    #[test]
    #[should_panic(expected = "second must be in [0, 99]")]
    fn test_from_ymd_hms0_second_one_hundred() {
        DateTime::from_ymd_hms0(0, 0, 0, 0, 0, 100);
    }

    #[test]
    #[should_panic(expected = "day must be in [1, 5] for month 13 of year 1")]
    fn test_from_ymd_sixth_complementary_day_of_a_year_with_365_days() {
        DateTime::from_ymd(1, 13, 6);
    }

    #[test]
    #[should_panic(expected = "day0 must be in [0, 5] for month0 12 of year0 2")]
    fn test_from_ymd0_seventh_complementary_day_of_a_sextile_year() {
        DateTime::from_ymd0(2, 12, 6);
    }
}
