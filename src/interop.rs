//! Conversions to and from the `time` crate (feature `time`).

use crate::date::{Date, Timestamp};
use crate::error::{Error, ErrorKind};

#[cfg_attr(docsrs, doc(cfg(feature = "time")))]
impl TryFrom<time::Date> for Date {
    type Error = Error;

    /// Fails for a year outside 1000–9999.
    fn try_from(date: time::Date) -> Result<Self, Error> {
        let year = u16::try_from(date.year()).map_err(|_| Error::new(ErrorKind::InvalidDate))?;
        Self::ymd(year, u8::from(date.month()), date.day())
    }
}

#[cfg_attr(docsrs, doc(cfg(feature = "time")))]
impl From<Date> for time::Date {
    fn from(date: Date) -> Self {
        let month = time::Month::try_from(date.month()).unwrap_or(time::Month::January);
        // Every `Date` is a valid calendar date within `time`'s range.
        Self::from_calendar_date(i32::from(date.year()), month, date.day()).unwrap_or(Self::MIN)
    }
}

#[cfg_attr(docsrs, doc(cfg(feature = "time")))]
impl TryFrom<time::PrimitiveDateTime> for Timestamp {
    type Error = Error;

    /// Truncates to the millisecond; fails for a year outside 1000–9999.
    fn try_from(at: time::PrimitiveDateTime) -> Result<Self, Error> {
        Self::new(Date::try_from(at.date())?, at.hour(), at.minute(), at.second(), at.millisecond())
    }
}

#[cfg_attr(docsrs, doc(cfg(feature = "time")))]
impl From<Timestamp> for time::PrimitiveDateTime {
    fn from(at: Timestamp) -> Self {
        let time = time::Time::from_hms_milli(at.hour(), at.minute(), at.second(), at.millis())
            .unwrap_or(time::Time::MIDNIGHT);
        Self::new(at.date().into(), time)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips() {
        let date = Date::ymd(2028, 2, 29).unwrap();
        let theirs: time::Date = date.into();
        assert_eq!(Date::try_from(theirs).unwrap(), date);
        let at = Timestamp::new(date, 23, 59, 58, 999).unwrap();
        let theirs: time::PrimitiveDateTime = at.into();
        assert_eq!(Timestamp::try_from(theirs).unwrap(), at);
        let early = time::Date::from_calendar_date(999, time::Month::December, 31).unwrap();
        assert!(Date::try_from(early).is_err());
    }
}
