use crate::*;
use std::ops::{Add, AddAssign};

// DateTime to chrono stuff

impl TryFrom<DateTime> for chrono::DateTime<chrono::Utc> {
    type Error = ();

    fn try_from(value: DateTime) -> Result<Self, Self::Error> {
        match Self::from_timestamp(value.timestamp().to_unix(), 0) {
            Some(dt) => Ok(dt),
            None => Err(()),
        }
    }
}

impl TryFrom<DateTime> for chrono::NaiveDateTime {
    type Error = ();

    fn try_from(value: DateTime) -> Result<Self, Self::Error> {
        let ts = value.timestamp().to_unix();
        match chrono::DateTime::from_timestamp(ts, 0) {
            Some(dt) => Ok(dt.naive_utc()),
            None => Err(()),
        }
    }
}

impl TryFrom<DateTime> for chrono::NaiveDate {
    type Error = ();

    fn try_from(value: DateTime) -> Result<Self, Self::Error> {
        let naive_dt: chrono::NaiveDateTime = value.try_into()?;
        Ok(naive_dt.date())
    }
}

// Chrono stuff to DateTime

impl<Tz: chrono::TimeZone> From<chrono::DateTime<Tz>> for DateTime {
    fn from(value: chrono::DateTime<Tz>) -> Self {
        let ts = value.timestamp();
        let ts = Timestamp::from_unix(ts);
        Self::from_timestamp(ts)
    }
}

impl TryFrom<chrono::NaiveDateTime> for DateTime {
    type Error = ();

    fn try_from(value: chrono::NaiveDateTime) -> Result<Self, Self::Error> {
        let ts = value.and_utc().timestamp();
        let ts = Timestamp::from_unix(ts);
        Ok(Self::from_timestamp(ts))
    }
}

impl TryFrom<chrono::NaiveDate> for DateTime {
    type Error = ();

    fn try_from(value: chrono::NaiveDate) -> Result<Self, Self::Error> {
        let naive_dt = value.and_hms_opt(0, 0, 0).ok_or(())?;
        let ts = naive_dt.and_utc().timestamp();
        let ts = Timestamp::from_unix(ts);
        Ok(Self::from_timestamp(ts))
    }
}

impl Add<chrono::Duration> for DateTime {
    type Output = Self;

    fn add(self, rhs: chrono::Duration) -> Self::Output {
        let seconds = self.timestamp().seconds
            + rhs.num_seconds() * REPUBLICAN_SECONDS_PER_DAY / GREGORIAN_SECONDS_PER_DAY;
        Self::from_timestamp(Timestamp { seconds })
    }
}

impl AddAssign<chrono::Duration> for DateTime {
    fn add_assign(&mut self, rhs: chrono::Duration) {
        let ts = self.timestamp().seconds
            + rhs.num_seconds() * REPUBLICAN_SECONDS_PER_DAY / GREGORIAN_SECONDS_PER_DAY;
        *self = Self::from_timestamp(Timestamp { seconds: ts });
    }
}

// Date to chrono stuff

impl TryFrom<Date> for chrono::DateTime<chrono::Utc> {
    type Error = ();

    fn try_from(value: Date) -> Result<Self, Self::Error> {
        match Self::from_timestamp(value.timestamp().to_unix(), 0) {
            Some(dt) => Ok(dt),
            None => Err(()),
        }
    }
}

impl TryFrom<Date> for chrono::NaiveDateTime {
    type Error = ();

    fn try_from(value: Date) -> Result<Self, Self::Error> {
        let ts = value.timestamp().to_unix();
        match chrono::DateTime::from_timestamp(ts, 0) {
            Some(dt) => Ok(dt.naive_utc()),
            None => Err(()),
        }
    }
}

/// Returns the Gregorian day that has the same daylight as the Republican day.
///
/// Both days start at midnight, but at different meridians: Paris and Greenwich.
/// In mean time, a Republican day starts at 23:50:39 UTC of the previous day.
/// In solar time, it starts near midnight UTC, on one side or the other.
/// This conversion uses noon, which is in the same day for both.
impl TryFrom<Date> for chrono::NaiveDate {
    type Error = ();

    fn try_from(value: Date) -> Result<Self, Self::Error> {
        let noon = Timestamp {
            seconds: value.timestamp().seconds + SECONDS_PER_DAY / 2,
        };
        match chrono::DateTime::from_timestamp(noon.to_unix(), 0) {
            Some(dt) => Ok(dt.date_naive()),
            None => Err(()),
        }
    }
}

// Chrono stuff to Date

impl<Tz: chrono::TimeZone> From<chrono::DateTime<Tz>> for Date {
    fn from(value: chrono::DateTime<Tz>) -> Self {
        let ts = value.timestamp();
        let ts = Timestamp::from_unix(ts);
        Self::from_timestamp(ts)
    }
}

impl TryFrom<chrono::NaiveDateTime> for Date {
    type Error = ();

    fn try_from(value: chrono::NaiveDateTime) -> Result<Self, Self::Error> {
        let ts = value.and_utc().timestamp();
        let ts = Timestamp::from_unix(ts);
        Ok(Self::from_timestamp(ts))
    }
}

/// Returns the Republican day that has the same daylight as the Gregorian day.
///
/// This conversion uses noon, because midnight UTC can be in the previous day in solar time.
impl TryFrom<chrono::NaiveDate> for Date {
    type Error = ();

    fn try_from(value: chrono::NaiveDate) -> Result<Self, Self::Error> {
        let naive_dt = value.and_hms_opt(12, 0, 0).ok_or(())?;
        let ts = naive_dt.and_utc().timestamp();
        let ts = Timestamp::from_unix(ts);
        Ok(Self::from_timestamp(ts))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn gregorian(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    #[test]
    fn known_days_convert_in_both_directions() {
        for (republican, naive_date) in [
            // First day of the Republic.
            (Date::from_ymd(1, 1, 1), gregorian(1792, 9, 22)),
            // 9 Thermidor, year II.
            (Date::from_ymd(2, 11, 9), gregorian(1794, 7, 27)),
            // 18 Brumaire, year VIII.
            (Date::from_ymd(8, 2, 18), gregorian(1799, 11, 9)),
        ] {
            assert_eq!(NaiveDate::try_from(republican.clone()), Ok(naive_date));
            assert_eq!(Date::try_from(naive_date), Ok(republican));
        }
    }

    #[test]
    fn every_day_returns_to_itself() {
        // Two short periods: each one contains all the values of the equation of time,
        // and the solar computations are slow without optimization.
        for (first_year, last_year) in [(1793, 1797), (2024, 2028)] {
            let last = gregorian(last_year, 1, 1);
            let mut day = gregorian(first_year, 1, 1);
            let mut previous: Option<Date> = None;
            while day < last {
                let republican = Date::try_from(day).unwrap();
                assert_eq!(NaiveDate::try_from(republican.clone()), Ok(day));
                assert!(previous.is_none_or(|previous| previous < republican));
                previous = Some(republican);
                day = day.succ_opt().unwrap();
            }
        }
    }
}
