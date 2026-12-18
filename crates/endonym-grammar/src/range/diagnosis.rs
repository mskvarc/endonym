//! Turns the failure a range parse stopped with into the [`ParseError`] that names its defect.

use crate::{
    range::{ParseError, ParseErrorKind, is_wildcard},
    subtag::{
        subtag_defect::{subtag_at, subtag_defect},
        subtag_failure::SubtagFailure,
    },
};

/// The defect of `text` that `failure` stopped at.
///
/// Each position of a range takes one shape of subtag, so the subtag at the stop offset names the defect. A `*` there is one a basic range takes only alone. A malformed subtag is reported as such. A well-formed subtag of letters and digits fails only as the first subtag, which holds letters only.
pub(crate) fn diagnose(text: &str, failure: SubtagFailure) -> ParseError {
    let offset = failure.offset();
    if subtag_at(text, offset).is_some_and(is_wildcard) {
        return ParseError::new(offset, ParseErrorKind::MisplacedWildcard);
    }
    subtag_defect(text, offset).map_or(ParseError::new(offset, ParseErrorKind::DigitInFirstSubtag), |(at, defect)| {
        ParseError::malformed(at, defect)
    })
}

#[cfg(test)]
mod tests {
    use crate::range::{ParseError, ParseErrorKind, parse_basic_range, parse_extended_range};

    /// The byte offset and kind of the error that refuses `text` as a basic range.
    fn basic(text: &str) -> Result<(), (usize, ParseErrorKind)> {
        parse_basic_range(text).map_err(|error: ParseError| (error.offset(), error.kind()))
    }

    /// The byte offset and kind of the error that refuses `text` as an extended range.
    fn extended(text: &str) -> Result<(), (usize, ParseErrorKind)> {
        parse_extended_range(text).map_err(|error: ParseError| (error.offset(), error.kind()))
    }

    #[test]
    fn a_malformed_subtag_is_reported_by_its_defect() {
        assert_eq!(basic("de-"), Err((3, ParseErrorKind::EmptySubtag)));
        assert_eq!(basic("de_DE"), Err((2, ParseErrorKind::InvalidCharacter('_'))));
        assert_eq!(extended("de-*x"), Err((3, ParseErrorKind::InvalidCharacter('*'))));
        assert_eq!(extended("toolongsub-*"), Err((0, ParseErrorKind::SubtagTooLong)));
    }

    #[test]
    fn a_digit_in_the_first_subtag_is_reported_at_the_start_of_the_subtag() {
        assert_eq!(basic("1de"), Err((0, ParseErrorKind::DigitInFirstSubtag)));
        assert_eq!(extended("de1-*"), Err((0, ParseErrorKind::DigitInFirstSubtag)));
    }

    #[test]
    fn a_star_a_basic_range_does_not_take_is_misplaced() {
        assert_eq!(basic("de-*-DE"), Err((3, ParseErrorKind::MisplacedWildcard)));
        assert_eq!(basic("*-*"), Err((0, ParseErrorKind::MisplacedWildcard)));
    }
}
