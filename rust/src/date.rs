use crate::validation::{InvalidDate, validate_month_day};
use crate::years::try_republican_year0;
use crate::*;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year0: i64,
    month0: i64,
    day0: i64,
}

impl Date {
    pub fn from_timestamp(timestamp: Timestamp) -> Self {
        let year0 = ts_to_year0(timestamp.seconds);
        let seconds_in_year = timestamp.seconds - get_year_start0(year0);

        let month0 = seconds_in_year.div_euclid(SECONDS_PER_MONTH);
        let seconds_in_month = seconds_in_year.rem_euclid(SECONDS_PER_MONTH);

        let day0 = seconds_in_month.div_euclid(SECONDS_PER_DAY);

        Self {
            year0,
            month0,
            day0,
        }
    }

    /// Creates a date from a year, a month and a day, all counted from 1.
    ///
    /// Year 1 follows year -1. Year 0 does not exist.
    /// The 13th month has 5 days, or 6 days in a sextile year.
    ///
    /// # Panics
    ///
    /// Panics if:
    /// - year is 0,
    /// - month is not in [1, 13],
    /// - day is not in [1, 30] for months 1 to 12,
    /// - day is not in [1, 5] for month 13 of a year with 365 days,
    /// - day is not in [1, 6] for month 13 of a year with 366 days.
    ///
    /// Use [`Date::try_from_ymd`] to get `None` instead of a panic.
    #[track_caller]
    pub fn from_ymd(year: i64, month: i64, day: i64) -> Self {
        Self::checked_from_ymd(year, month, day).unwrap_or_else(|error| panic!("{error}"))
    }

    /// Creates a date from a year, a month and a day, all counted from 1.
    ///
    /// Returns `None` in the cases where [`Date::from_ymd`] panics.
    pub fn try_from_ymd(year: i64, month: i64, day: i64) -> Option<Self> {
        Self::checked_from_ymd(year, month, day).ok()
    }

    fn checked_from_ymd(year: i64, month: i64, day: i64) -> Result<Self, InvalidDate> {
        let year0 = try_republican_year0(year).ok_or(InvalidDate::YearZero)?;
        validate_month_day(year0, month, day, 1)?;
        Ok(Self {
            year0,
            month0: month - 1,
            day0: day - 1,
        })
    }

    /// Creates a date from a year, a month and a day, all counted from 0.
    ///
    /// Year0 0 is year 1, and year0 -1 is year -1.
    /// The month0 12 has 5 days, or 6 days in a sextile year.
    ///
    /// # Panics
    ///
    /// Panics if:
    /// - month0 is not in [0, 12],
    /// - day0 is not in [0, 29] for months 0 to 11,
    /// - day0 is not in [0, 4] for month0 12 of a year with 365 days,
    /// - day0 is not in [0, 5] for month0 12 of a year with 366 days.
    ///
    /// Use [`Date::try_from_ymd0`] to get `None` instead of a panic.
    #[track_caller]
    pub fn from_ymd0(year0: i64, month0: i64, day0: i64) -> Self {
        Self::checked_from_ymd0(year0, month0, day0).unwrap_or_else(|error| panic!("{error}"))
    }

    /// Creates a date from a year, a month and a day, all counted from 0.
    ///
    /// Returns `None` in the cases where [`Date::from_ymd0`] panics.
    pub fn try_from_ymd0(year0: i64, month0: i64, day0: i64) -> Option<Self> {
        Self::checked_from_ymd0(year0, month0, day0).ok()
    }

    fn checked_from_ymd0(year0: i64, month0: i64, day0: i64) -> Result<Self, InvalidDate> {
        validate_month_day(year0, month0, day0, 0)?;
        Ok(Self {
            year0,
            month0,
            day0,
        })
    }

    /// Returns the franciade number starting from 0.
    ///
    /// A franciade is defined as 4 years, the first franciade ending in year 3.
    /// It is *not* defined as a period of years ending with a sextile year.
    /// Not all franciades are `365*4+1` days long.
    pub fn franciade0(&self) -> i64 {
        ((self.year0 + 2) / 4) - 1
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

    /// Returns the timestamp
    pub fn timestamp(&self) -> Timestamp {
        Timestamp {
            seconds: get_year_start0(self.year0)
                + self.month0 * SECONDS_PER_MONTH
                + self.day0 * SECONDS_PER_DAY,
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

    // Year 1 has 365 days, so 5 complementary days. Year 3 is sextile: it has 366 days, so 6.

    #[test]
    fn test_last_complementary_day_of_a_year_with_365_days() {
        let date = Date::from_ymd(1, 13, 5);
        assert_eq!(date.day_name(), "Récompenses");
        assert_eq!(
            date.timestamp().seconds,
            get_year_start(2) - SECONDS_PER_DAY
        );
        assert_eq!(Date::from_timestamp(date.timestamp()), date);
        assert_eq!(Date::try_from_ymd(1, 13, 5), Some(date));
    }

    #[test]
    fn test_last_complementary_day_of_a_sextile_year() {
        let date = Date::from_ymd(3, 13, 6);
        assert_eq!(date.day_name(), "Révolution");
        assert_eq!(
            date.timestamp().seconds,
            get_year_start(4) - SECONDS_PER_DAY
        );
        assert_eq!(Date::from_timestamp(date.timestamp()), date);
        assert_eq!(Date::from_ymd0(2, 12, 5), date);
        assert_eq!(Date::try_from_ymd(3, 13, 6), Some(date));
    }

    #[test]
    fn test_try_from_ymd_rejects_invalid_input() {
        assert_eq!(Date::try_from_ymd(0, 1, 1), None);
        assert_eq!(Date::try_from_ymd(1, 0, 1), None);
        assert_eq!(Date::try_from_ymd(1, 14, 1), None);
        assert_eq!(Date::try_from_ymd(1, 1, 0), None);
        assert_eq!(Date::try_from_ymd(1, 1, 31), None);
        assert_eq!(Date::try_from_ymd(1, 12, 31), None);
        assert_eq!(Date::try_from_ymd(1, 13, 0), None);
        assert_eq!(Date::try_from_ymd(1, 13, 6), None);
        assert_eq!(Date::try_from_ymd(1, 13, 7), None);
        assert_eq!(Date::try_from_ymd(1, 13, 30), None);
        assert_eq!(Date::try_from_ymd(3, 13, 7), None);
        assert_eq!(Date::try_from_ymd(3, 13, 30), None);
        assert_eq!(Date::try_from_ymd(-1, 13, 6), None);
    }

    #[test]
    fn test_try_from_ymd0_rejects_invalid_input() {
        assert_eq!(Date::try_from_ymd0(0, -1, 0), None);
        assert_eq!(Date::try_from_ymd0(0, 13, 0), None);
        assert_eq!(Date::try_from_ymd0(0, 0, -1), None);
        assert_eq!(Date::try_from_ymd0(0, 0, 30), None);
        assert_eq!(Date::try_from_ymd0(0, 12, -1), None);
        assert_eq!(Date::try_from_ymd0(0, 12, 5), None);
        assert_eq!(Date::try_from_ymd0(0, 12, 29), None);
        assert_eq!(Date::try_from_ymd0(2, 12, 6), None);
        assert!(Date::try_from_ymd0(0, 12, 4).is_some());
        assert!(Date::try_from_ymd0(2, 12, 5).is_some());
    }

    #[test]
    fn test_only_days_inside_the_year_are_valid() {
        for year in (-300..=-1).chain(1..=300).chain(1300..=1310) {
            let year_start = get_year_start(year);
            let year_end = get_year_start(year + if year == -1 { 2 } else { 1 });
            for month in 0..=14 {
                for day in 0..=31 {
                    let days_in_month = if month == 13 {
                        get_day_count(year) - 360
                    } else {
                        30
                    };
                    let valid = (1..=13).contains(&month) && (1..=days_in_month).contains(&day);
                    let date = Date::try_from_ymd(year, month, day);
                    assert_eq!(date.is_some(), valid, "{year}-{month}-{day}");
                    if let Some(date) = date {
                        let seconds = date.timestamp().seconds;
                        assert!((year_start..year_end).contains(&seconds));
                        assert_eq!(Date::from_timestamp(date.timestamp()), date);
                        // These calls must not panic.
                        date.day_name();
                        date.to_string_default();
                    }
                }
            }
        }
    }

    #[test]
    #[should_panic(expected = "year cannot be 0")]
    fn test_from_ymd_year_zero() {
        Date::from_ymd(0, 1, 1);
    }

    #[test]
    #[should_panic(expected = "month must be in [1, 13]")]
    fn test_from_ymd_month_zero() {
        Date::from_ymd(1, 0, 1);
    }

    #[test]
    #[should_panic(expected = "month must be in [1, 13]")]
    fn test_from_ymd_month_fourteen() {
        Date::from_ymd(1, 14, 1);
    }

    #[test]
    #[should_panic(expected = "day must be in [1, 30] for month 1 of year 1")]
    fn test_from_ymd_day_zero() {
        Date::from_ymd(1, 1, 0);
    }

    #[test]
    #[should_panic(expected = "day must be in [1, 30] for month 12 of year 1")]
    fn test_from_ymd_day_thirty_one() {
        Date::from_ymd(1, 12, 31);
    }

    #[test]
    #[should_panic(expected = "day must be in [1, 5] for month 13 of year 1")]
    fn test_from_ymd_sixth_complementary_day_of_a_year_with_365_days() {
        Date::from_ymd(1, 13, 6);
    }

    #[test]
    #[should_panic(expected = "day must be in [1, 5] for month 13 of year 1")]
    fn test_from_ymd_day_thirty_of_complementary_days() {
        Date::from_ymd(1, 13, 30);
    }

    #[test]
    #[should_panic(expected = "day must be in [1, 6] for month 13 of year 3")]
    fn test_from_ymd_seventh_complementary_day_of_a_sextile_year() {
        Date::from_ymd(3, 13, 7);
    }

    #[test]
    #[should_panic(expected = "month0 must be in [0, 12]")]
    fn test_from_ymd0_month0_thirteen() {
        Date::from_ymd0(0, 13, 0);
    }

    #[test]
    #[should_panic(expected = "month0 must be in [0, 12]")]
    fn test_from_ymd0_month0_negative() {
        Date::from_ymd0(0, -1, 0);
    }

    #[test]
    #[should_panic(expected = "day0 must be in [0, 29] for month0 0 of year0 0")]
    fn test_from_ymd0_day0_thirty() {
        Date::from_ymd0(0, 0, 30);
    }

    #[test]
    #[should_panic(expected = "day0 must be in [0, 4] for month0 12 of year0 0")]
    fn test_from_ymd0_sixth_complementary_day_of_a_year_with_365_days() {
        Date::from_ymd0(0, 12, 5);
    }

    #[test]
    #[should_panic(expected = "day0 must be in [0, 5] for month0 12 of year0 2")]
    fn test_from_ymd0_seventh_complementary_day_of_a_sextile_year() {
        Date::from_ymd0(2, 12, 6);
    }
}
