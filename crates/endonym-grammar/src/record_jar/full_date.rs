//! The `full-date` of RFC 3339, the format of every date in the registry.

use crate::{
    Input,
    core_rules::is_digit,
    record_jar::{ParseError, ParseErrorKind},
};
use core::{fmt, str::FromStr};
use winnow::{Parser, combinator::eof, error::EmptyError, stream::Location, token::take_while};

/// A date written as a `full-date` of RFC 3339 section 5.6, the format RFC 5646 section 3.1.1 gives every date of the registry, as its three numbers.
///
/// A `full-date` holds a year of four digits and a month and a day of two. The reader checks whether they name a day of the calendar. Dates order as the calendar does, by year, then month, then day.
///
/// ```
/// use endonym_grammar::record_jar::parse_record_jar;
///
/// let mut records = parse_record_jar("File-Date: 2026-11-30\n")?;
/// let date = records
///     .next()
///     .and_then(|record| record.fields().next())
///     .map(|field| field.body().full_date())
///     .transpose()?;
/// assert_eq!(
///     date.map(|date| (date.year(), date.month(), date.day())),
///     Some((2026, 11, 30))
/// );
/// assert_eq!(
///     date.map(|date| date.to_string()).as_deref(),
///     Some("2026-11-30")
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FullDate {
    /// `date-fullyear`, four digits.
    year: u16,
    /// `date-month`, two digits.
    month: u8,
    /// `date-mday`, two digits.
    day: u8,
}

impl FullDate {
    /// The year, `0` to `9999`.
    #[must_use]
    pub const fn year(&self) -> u16 {
        self.year
    }

    /// The month as written, `0` to `99`.
    #[must_use]
    pub const fn month(&self) -> u8 {
        self.month
    }

    /// The day of the month as written, `0` to `99`.
    #[must_use]
    pub const fn day(&self) -> u8 {
        self.day
    }
}

impl fmt::Display for FullDate {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// Reads `text` as a `full-date`, `date-fullyear "-" date-month "-" date-mday` (RFC 3339 section 5.6), which is four digits, `-`, two digits, `-` and two digits.
///
/// # Errors
///
/// A [`ParseError`] of [`ParseErrorKind::InvalidDate`] at the start of the first part of `text` that breaks the format.
pub(crate) fn parse_full_date(text: &str) -> Result<FullDate, ParseError> {
    let mut input = Input::new(text);
    (digits(4), '-', digits(2), '-', digits(2), eof)
        .map(|(year, _, month, _, day, _)| FullDate { year, month, day })
        .parse_next(&mut input)
        .map_err(|_: EmptyError| ParseError::new(input.current_token_start(), ParseErrorKind::InvalidDate))
}

/// `count` digits, read as a number.
fn digits<'i, T: FromStr>(count: usize) -> impl Parser<Input<'i>, T, EmptyError> {
    take_while(count, is_digit).try_map(str::parse)
}

#[cfg(test)]
mod tests {
    use crate::record_jar::{FullDate, ParseError, ParseErrorKind, full_date::parse_full_date};

    /// The byte offset where `text` stops being a `full-date`, checked to be refused as an invalid date; `None` when `text` is one.
    fn refused_at(text: &str) -> Option<usize> {
        parse_full_date(text).err().map(|error: ParseError| {
            assert_eq!(error.kind(), ParseErrorKind::InvalidDate);
            error.offset()
        })
    }

    #[test]
    fn a_full_date_is_read_as_its_numbers() -> Result<(), ParseError> {
        assert_eq!(parse_full_date("2004-06-28")?, FullDate { year: 2004, month: 6, day: 28 });
        assert_eq!(parse_full_date("0000-99-00")?, FullDate { year: 0, month: 99, day: 0 });
        Ok(())
    }

    #[test]
    fn dates_order_as_the_calendar_does() -> Result<(), ParseError> {
        assert!(parse_full_date("2025-12-31")? < parse_full_date("2026-01-01")?);
        assert!(parse_full_date("2026-01-31")? < parse_full_date("2026-02-01")?);
        assert!(parse_full_date("2026-02-01")? < parse_full_date("2026-02-02")?);
        Ok(())
    }

    #[test]
    fn a_date_of_another_shape_is_refused_where_its_part_breaks_it() {
        assert_eq!(refused_at(""), Some(0));
        assert_eq!(refused_at("26-11-30"), Some(0));
        assert_eq!(refused_at("2026/11/30"), Some(4));
        assert_eq!(refused_at("2026-1-30"), Some(5));
        assert_eq!(refused_at("2026-11-3"), Some(8));
        assert_eq!(refused_at("2026-11-300"), Some(10));
        assert_eq!(refused_at("+2026-11-30"), Some(0));
    }
}
