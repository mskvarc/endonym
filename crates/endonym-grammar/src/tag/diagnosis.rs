//! Turns the failure a parse stopped with into the [`ParseError`] that names its defect.

use crate::{
    subtag::subtag_defect::subtag_defect,
    tag::{
        ParseError,
        ParseErrorKind,
        failure::{Cause, Failure},
    },
};

/// The defect of `text` that `failure` stopped at.
///
/// A subtag at the stop offset that is empty, holds a character outside `alphanum` or is longer than eight characters fits no production, so it is reported as malformed rather than as misplaced. Otherwise the cause of the failure decides.
pub(crate) fn diagnose(text: &str, failure: Failure) -> ParseError {
    malformed_subtag(text, failure.offset()).unwrap_or_else(|| structural_defect(failure))
}

/// The defect of the subtag that starts at `offset`; `None` when that subtag is well-formed on its own or missing at the end of the text.
fn malformed_subtag(text: &str, offset: usize) -> Option<ParseError> {
    subtag_defect(text, offset).map(|(at, defect)| ParseError::malformed(at, defect))
}

/// The defect the cause of `failure` names, reported at the offset where a caller looks for it. That offset is the subtag that does not fit, or the singleton of an empty extension or private use section.
const fn structural_defect(failure: Failure) -> ParseError {
    match failure.cause() {
        Cause::Unexpected(expected) => ParseError::new(failure.offset(), ParseErrorKind::Misplaced { expected }),
        Cause::TooManyExtlangs => ParseError::new(failure.offset(), ParseErrorKind::TooManyExtlangs),
        Cause::EmptyExtension { singleton } => ParseError::new(singleton, ParseErrorKind::EmptyExtension),
        Cause::EmptyPrivateUse { singleton } => ParseError::new(singleton, ParseErrorKind::EmptyPrivateUse),
        Cause::TooLong => ParseError::new(failure.offset(), ParseErrorKind::TooLong),
    }
}

#[cfg(test)]
mod tests {
    use crate::tag::{
        Expected,
        ExpectedSet,
        ParseError,
        ParseErrorKind,
        diagnosis::diagnose,
        failure::{Cause, Failure},
    };

    #[test]
    fn an_empty_subtag_after_a_dash_is_reported_before_the_cause() {
        let failure = Failure::new(2, Cause::EmptyPrivateUse { singleton: 0 });
        assert_eq!(diagnose("x--", failure), ParseError::new(2, ParseErrorKind::EmptySubtag));
    }

    #[test]
    fn a_missing_subtag_at_the_end_is_reported_by_the_cause() {
        let failure = Failure::new(4, Cause::EmptyExtension { singleton: 3 });
        assert_eq!(diagnose("en-a", failure), ParseError::new(3, ParseErrorKind::EmptyExtension));
    }

    #[test]
    fn the_first_invalid_character_of_the_subtag_is_reported_at_its_own_offset() {
        let failure = Failure::new(3, Cause::expected(Expected::Region));
        assert_eq!(diagnose("en-U$S", failure), ParseError::new(4, ParseErrorKind::InvalidCharacter('$')));
    }

    #[test]
    fn a_well_formed_subtag_is_reported_as_misplaced() {
        let failure = Failure::new(0, Cause::expected(Expected::Language));
        assert_eq!(
            diagnose("123", failure),
            ParseError::new(
                0,
                ParseErrorKind::Misplaced {
                    expected: ExpectedSet::only(Expected::Language)
                }
            )
        );
    }

    #[test]
    fn an_offset_inside_a_multibyte_character_falls_back_to_the_cause() {
        let failure = Failure::new(1, Cause::expected(Expected::Language));
        assert_eq!(
            diagnose("ü", failure),
            ParseError::new(
                1,
                ParseErrorKind::Misplaced {
                    expected: ExpectedSet::only(Expected::Language)
                }
            )
        );
    }
}
