//! The dates of the registry.

use core::fmt;
use endonym_grammar::record_jar::FullDate;

/// A day of the calendar, as the registry gives its `File-Date` and the `Added` and `Deprecated` fields of its records (RFC 5646 section 3.1.2).
///
/// The registry writes each date as a `full-date` of RFC 3339 section 5.6 (RFC 5646 section 3.1.1), and the loader keeps only one that names a day of the proleptic Gregorian calendar, so `2005-02-30` is refused. Dates order as the calendar does, and `Display` writes the `full-date`.
///
/// ```
/// use endonym::registry::{BundledRegistry, SubtagRegistry};
///
/// let date = BundledRegistry.file_date();
/// assert_eq!((date.year(), date.month(), date.day()), (2026, 11, 30));
/// assert_eq!(date.to_string(), "2026-11-30");
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    /// The year, `0` to `9999`.
    year: u16,
    /// The month, `1` to `12`.
    month: u8,
    /// The day of the month, from `1` to the length of the month.
    day: u8,
}

impl Date {
    /// The date `full_date` names; `None` when it names no day of the calendar, such as `2005-02-30` or `2005-13-01`.
    pub(crate) const fn from_full_date(full_date: FullDate) -> Option<Date> {
        let (year, month, day) = (full_date.year(), full_date.month(), full_date.day());
        if day >= 1 && day <= days_in_month(year, month) {
            Some(Date { year, month, day })
        } else {
            None
        }
    }

    /// The date of `year`, `month` and `day`, which the loader has checked.
    #[cfg(feature = "bundled-registry")]
    pub(crate) const fn from_checked(year: u16, month: u8, day: u8) -> Date {
        Date { year, month, day }
    }

    /// The year, `0` to `9999`.
    #[must_use]
    pub const fn year(self) -> u16 {
        self.year
    }

    /// The month, `1` to `12`.
    #[must_use]
    pub const fn month(self) -> u8 {
        self.month
    }

    /// The day of the month, `1` to `31`.
    #[must_use]
    pub const fn day(self) -> u8 {
        self.day
    }
}

impl fmt::Display for Date {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// How many days `month` of `year` has in the proleptic Gregorian calendar; `0` for a number that is no month.
const fn days_in_month(year: u16, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _no_such_month => 0,
    }
}

/// Whether `year` has a 29 February, which a year divisible by 4 has unless it is a century not divisible by 400.
const fn is_leap_year(year: u16) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

#[cfg(test)]
mod tests {
    use crate::registry::{Date, date::is_leap_year};
    use alloc::{format, string::ToString};
    use endonym_grammar::record_jar::{FullDate, parse_record_jar};

    /// The `full-date` `text`, as the grammar reads it from a field body.
    fn full_date(text: &str) -> anyhow::Result<FullDate> {
        let record_jar = format!("Added: {text}\n");
        let field = parse_record_jar(&record_jar)?
            .next()
            .and_then(|record| record.fields().next())
            .ok_or_else(|| anyhow::anyhow!("one field"))?;
        Ok(field.body().full_date()?)
    }

    #[test]
    fn a_day_of_the_calendar_is_a_date_shown_as_its_full_date() -> anyhow::Result<()> {
        let date = Date::from_full_date(full_date("2005-10-16")?).ok_or_else(|| anyhow::anyhow!("a day"))?;
        assert_eq!((date.year(), date.month(), date.day()), (2005, 10, 16));
        assert_eq!(date.to_string(), "2005-10-16");
        assert_eq!(
            Date::from_full_date(full_date("0001-01-01")?).map(|date| date.to_string()).as_deref(),
            Some("0001-01-01")
        );
        Ok(())
    }

    #[test]
    fn a_full_date_that_names_no_day_is_no_date() -> anyhow::Result<()> {
        for text in ["2005-02-30", "2005-13-01", "2005-00-10", "2005-10-00", "2005-04-31", "1900-02-29", "2023-02-29"] {
            assert_eq!(Date::from_full_date(full_date(text)?), None, "{text}");
        }
        for text in ["2000-02-29", "2024-02-29", "2005-12-31", "0000-02-29"] {
            assert!(Date::from_full_date(full_date(text)?).is_some(), "{text}");
        }
        Ok(())
    }

    #[test]
    fn a_leap_year_is_divisible_by_4_except_centuries_not_divisible_by_400() {
        assert!(is_leap_year(2024) && is_leap_year(2000) && is_leap_year(0));
        assert!(!is_leap_year(2023) && !is_leap_year(1900) && !is_leap_year(2100));
    }

    #[test]
    fn dates_order_as_the_calendar_does() -> anyhow::Result<()> {
        let date = |text: &str| -> anyhow::Result<Option<Date>> { Ok(Date::from_full_date(full_date(text)?)) };
        assert!(date("2025-12-31")? < date("2026-01-01")?);
        assert!(date("2026-01-31")? < date("2026-02-01")?);
        assert!(date("2026-02-01")? < date("2026-02-02")?);
        Ok(())
    }
}
