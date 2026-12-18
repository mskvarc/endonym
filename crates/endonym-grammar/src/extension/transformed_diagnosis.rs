//! Turns the failure a `-t-` parse stopped with into the [`TransformedParseError`] that names its defect.

use crate::{
    extension::{
        TransformedParseError,
        TransformedParseErrorKind,
        transformed_failure::{TransformedCause, TransformedFailure},
    },
    subtag::{
        subtag_defect::{subtag_at, subtag_defect},
        subtag_failure::SubtagFailure,
    },
};

/// The most characters of a subtag that, standing where the grammar stops, can only have been meant as a field separator.
const SEPARATOR_LENGTH: usize = 2;

/// The defect of `text`, the subtags of a `-t-` extension, that `failure` stopped at.
///
/// A malformed subtag is reported as such. Otherwise the cause decides, and an unexpected subtag is told apart by its length. Field subtags have three to eight characters and the source language has its short subtags only in fixed places, so a subtag of one or two characters is an invalid field separator and a longer one is misplaced.
pub(crate) fn diagnose(text: &str, failure: TransformedFailure) -> TransformedParseError {
    let offset = failure.offset();
    malformed_subtag(text, offset).unwrap_or_else(|| match failure.cause() {
        TransformedCause::Unexpected if subtag_at(text, offset).is_some_and(|subtag| subtag.len() <= SEPARATOR_LENGTH) => {
            TransformedParseError::new(offset, TransformedParseErrorKind::InvalidFieldSeparator)
        }
        TransformedCause::Unexpected => TransformedParseError::new(offset, TransformedParseErrorKind::MisplacedSubtag),
        TransformedCause::EmptyField { separator } => TransformedParseError::new(separator, TransformedParseErrorKind::EmptyField),
        TransformedCause::DuplicateFieldSeparator => TransformedParseError::new(offset, TransformedParseErrorKind::DuplicateFieldSeparator),
    })
}

/// The defect that `failure` stopped at in `text`, which should be one field separator. The defect is a malformed subtag, or else an invalid field separator.
pub(crate) fn diagnose_field_separator(text: &str, failure: SubtagFailure) -> TransformedParseError {
    let offset = failure.offset();
    malformed_subtag(text, offset).unwrap_or(TransformedParseError::new(offset, TransformedParseErrorKind::InvalidFieldSeparator))
}

/// The defect of the subtag that starts at `offset`; `None` when that subtag is well-formed on its own or missing at the end of the text.
fn malformed_subtag(text: &str, offset: usize) -> Option<TransformedParseError> {
    subtag_defect(text, offset).map(|(at, defect)| TransformedParseError::malformed(at, defect))
}

#[cfg(test)]
mod tests {
    use crate::{
        extension::{
            TransformedParseError,
            TransformedParseErrorKind,
            transformed_diagnosis::{diagnose, diagnose_field_separator},
            transformed_failure::{TransformedCause, TransformedFailure},
        },
        subtag::subtag_failure::SubtagFailure,
    };

    /// The failure of a subtag at byte `offset` that no rule of the extension expects there.
    fn unexpected(offset: usize) -> TransformedFailure {
        TransformedFailure::new(offset, TransformedCause::Unexpected)
    }

    #[test]
    fn a_malformed_subtag_is_reported_before_the_cause() {
        let failure = TransformedFailure::new(4, TransformedCause::EmptyField { separator: 1 });
        assert_eq!(diagnose("-m0-", failure), TransformedParseError::new(4, TransformedParseErrorKind::EmptySubtag));
    }

    #[test]
    fn an_unexpected_subtag_of_two_characters_is_an_invalid_field_separator() {
        assert_eq!(
            diagnose("-it-1a", unexpected(4)),
            TransformedParseError::new(4, TransformedParseErrorKind::InvalidFieldSeparator)
        );
    }

    #[test]
    fn an_unexpected_longer_subtag_is_misplaced() {
        assert_eq!(
            diagnose("-zh-yue", unexpected(4)),
            TransformedParseError::new(4, TransformedParseErrorKind::MisplacedSubtag)
        );
    }

    #[test]
    fn an_empty_field_is_reported_at_its_separator() {
        let failure = TransformedFailure::new(3, TransformedCause::EmptyField { separator: 1 });
        assert_eq!(diagnose("-m0", failure), TransformedParseError::new(1, TransformedParseErrorKind::EmptyField));
    }

    #[test]
    fn a_text_that_is_not_one_field_separator_is_an_invalid_field_separator_unless_malformed() {
        assert_eq!(
            diagnose_field_separator("abc", SubtagFailure::new(0)),
            TransformedParseError::new(0, TransformedParseErrorKind::InvalidFieldSeparator)
        );
        assert_eq!(
            diagnose_field_separator("m_", SubtagFailure::new(0)),
            TransformedParseError::new(1, TransformedParseErrorKind::InvalidCharacter('_'))
        );
    }
}
