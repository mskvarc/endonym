//! The body of a field, read as written with its folds and as the lines it unfolds into.

use crate::record_jar::{FullDate, ParseError, full_date::parse_full_date, record_jar_rule::SPACE};
use core::{
    fmt::{self, Write},
    iter::FusedIterator,
    str::Split,
};

/// The sequence that writes a range of values in a field body, `a..c` (RFC 5646 section 3.1.1).
const RANGE_SEPARATOR: &str = "..";

/// The body of a field, as [`FieldSpan::body`](crate::record_jar::FieldSpan::body) gives it.
///
/// A body may be folded onto several lines (RFC 5646 section 3.1.1). [`FieldBody::as_str`] gives it as written, line ends and indentation included, and [`Display`](fmt::Display) unfolds it, so each fold and the spaces around it read as one space.
///
/// ```
/// use endonym_grammar::record_jar::parse_record_jar;
///
/// let text = "Description: Han (Traditional variant) with Latin (alias for Hant +\n  Latn)\n";
/// let body = parse_record_jar(text)?
///     .flat_map(|record| record.fields())
///     .map(|field| field.body())
///     .next();
/// assert_eq!(
///     body.map(|body| body.to_string()),
///     Some(String::from(
///         "Han (Traditional variant) with Latin (alias for Hant + Latn)"
///     ))
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FieldBody<'a> {
    /// The body as written, from its first character after the separator to the last before its final line end.
    text: &'a str,
    /// Byte offset of the body in the registry.
    offset: usize,
}

/// The lines a field body unfolds into, each without its indentation, the spaces before its line end and the line end; from [`FieldBody::lines`].
#[derive(Debug, Clone)]
struct BodyLines<'a> {
    /// The text of each line still to come.
    lines: Split<'a, char>,
}

impl<'a> FieldBody<'a> {
    /// The body `text`, which starts at byte `offset` of its record or registry.
    pub(crate) const fn new(text: &'a str, offset: usize) -> FieldBody<'a> {
        FieldBody { text, offset }
    }

    /// The same body, `base` bytes further on.
    pub(crate) const fn after(self, base: usize) -> FieldBody<'a> {
        FieldBody::new(self.text, self.offset.saturating_add(base))
    }

    /// The body as written, its folds included; empty for an empty body.
    #[must_use]
    pub const fn as_str(&self) -> &'a str {
        self.text
    }

    /// Byte offset of the body in the registry.
    #[must_use]
    pub const fn offset(&self) -> usize {
        self.offset
    }

    /// The lines the body unfolds into; [`Display`](fmt::Display) joins them with one space.
    fn lines(&self) -> BodyLines<'a> {
        BodyLines { lines: self.text.split('\n') }
    }

    /// The body read as a date, the `full-date` of RFC 3339 section 5.6 that RFC 5646 section 3.1.1 writes every date of the registry in.
    ///
    /// ```
    /// use endonym_grammar::record_jar::parse_record_jar;
    ///
    /// let body = parse_record_jar("File-Date: 2026-11-30\n")?
    ///     .flat_map(|record| record.fields())
    ///     .map(|field| field.body())
    ///     .next();
    /// let date = body.map(|body| body.full_date()).transpose()?;
    /// assert_eq!(
    ///     date.map(|date| (date.year(), date.month(), date.day())),
    ///     Some((2026, 11, 30))
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// A [`ParseError`] of [`ParseErrorKind::InvalidDate`](crate::record_jar::ParseErrorKind::InvalidDate) at its byte offset in the registry when the body is not a `full-date`.
    pub fn full_date(&self) -> Result<FullDate, ParseError> {
        parse_full_date(self.text).map_err(|error| error.after(self.offset))
    }

    /// The two ends of a range of values written `a..c` (RFC 5646 section 3.1.1), such as `qaa` and `qtz` of `qaa..qtz`; `None` when the body holds no `..`.
    ///
    /// ```
    /// use endonym_grammar::record_jar::parse_record_jar;
    ///
    /// let body = parse_record_jar("Subtag: qaa..qtz\n")?
    ///     .flat_map(|record| record.fields())
    ///     .map(|field| field.body())
    ///     .next();
    /// assert_eq!(
    ///     body.and_then(|body| body.value_range()),
    ///     Some(("qaa", "qtz"))
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn value_range(&self) -> Option<(&'a str, &'a str)> {
        self.text.split_once(RANGE_SEPARATOR)
    }
}

// Written by hand, because the body shows its lines joined with one space, which no derive writes.
impl fmt::Display for FieldBody<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut lines = self.lines();
        if let Some(first) = lines.next() {
            formatter.write_str(first)?;
        }
        lines.try_for_each(|line| {
            formatter.write_char(SPACE)?;
            formatter.write_str(line)
        })
    }
}

impl<'a> Iterator for BodyLines<'a> {
    type Item = &'a str;

    // A line of a checked body holds `CR` only before its `LF`, and only the first line of a body that starts with a fold trims to nothing.
    fn next(&mut self) -> Option<&'a str> {
        self.lines
            .by_ref()
            .map(|line| line.strip_suffix('\r').unwrap_or(line).trim_matches(SPACE))
            .find(|line| !line.is_empty())
    }
}

impl FusedIterator for BodyLines<'_> {}

#[cfg(test)]
mod tests {
    extern crate std;

    use crate::record_jar::{FieldBody, ParseErrorKind};
    use std::{string::ToString, vec::Vec};

    #[test]
    fn a_folded_body_unfolds_with_one_space_for_each_fold() {
        let body = FieldBody::new("Interlingua (International Auxiliary Language\n  Association)", 0);
        assert_eq!(body.to_string(), "Interlingua (International Auxiliary Language Association)");
        assert_eq!(FieldBody::new("one \r\n   two\n three", 0).lines().collect::<Vec<_>>(), ["one", "two", "three"]);
    }

    #[test]
    fn a_body_that_starts_with_a_fold_unfolds_without_a_leading_space() {
        assert_eq!(FieldBody::new("\n  one", 0).to_string(), "one");
    }

    #[test]
    fn an_empty_body_has_no_lines() {
        assert_eq!(FieldBody::new("", 0).lines().count(), 0);
        assert_eq!(FieldBody::new("", 0).to_string(), "");
    }

    /// RFC 5646 section 3.1.1 writes a range of subtags as its two ends joined by "..", as in "a..c" and "11..13".
    #[test]
    fn a_body_of_two_ends_joined_by_two_dots_is_a_range() {
        assert_eq!(FieldBody::new("a..c", 0).value_range(), Some(("a", "c")));
        assert_eq!(FieldBody::new("11..13", 0).value_range(), Some(("11", "13")));
        assert_eq!(FieldBody::new("QM..QZ", 0).value_range(), Some(("QM", "QZ")));
    }

    #[test]
    fn a_body_without_two_dots_is_no_range() {
        assert_eq!(FieldBody::new("de", 0).value_range(), None);
    }

    #[test]
    fn a_date_is_refused_at_its_offset_in_the_registry() {
        assert_eq!(
            FieldBody::new("2026-1-30", 40).full_date().map_err(|error| (error.offset(), error.kind())),
            Err((45, ParseErrorKind::InvalidDate))
        );
    }

    #[test]
    fn spaces_inside_a_line_are_kept() {
        assert_eq!(FieldBody::new("a  b", 0).to_string(), "a  b");
    }
}
