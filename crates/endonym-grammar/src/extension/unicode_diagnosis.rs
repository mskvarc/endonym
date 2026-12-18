//! Turns the failure a `-u-` parse stopped with into the [`UnicodeParseError`] that names its defect.

use crate::{
    extension::{UnicodeParseError, UnicodeParseErrorKind},
    subtag::{subtag_defect::subtag_defect, subtag_failure::SubtagFailure},
};

/// The defect of `text` that `failure` stopped at.
///
/// A malformed subtag is reported as such. Any other subtag the grammar stops at stands where only a key can, and is not one. In an extension it is too short for an attribute or a type subtag, and a text checked as one key holds nothing else.
pub(crate) fn diagnose(text: &str, failure: SubtagFailure) -> UnicodeParseError {
    let offset = failure.offset();
    subtag_defect(text, offset).map_or(UnicodeParseError::new(offset, UnicodeParseErrorKind::InvalidKey), |(at, defect)| {
        UnicodeParseError::malformed(at, defect)
    })
}

#[cfg(test)]
mod tests {
    use crate::{
        extension::{UnicodeParseError, UnicodeParseErrorKind, unicode_diagnosis::diagnose},
        subtag::subtag_failure::SubtagFailure,
    };

    #[test]
    fn a_malformed_subtag_is_reported_by_its_defect() {
        assert_eq!(
            diagnose("-ca-", SubtagFailure::new(4)),
            UnicodeParseError::new(4, UnicodeParseErrorKind::EmptySubtag)
        );
        assert_eq!(
            diagnose("-c_", SubtagFailure::new(1)),
            UnicodeParseError::new(2, UnicodeParseErrorKind::InvalidCharacter('_'))
        );
        assert_eq!(
            diagnose("-abcdefghi", SubtagFailure::new(1)),
            UnicodeParseError::new(1, UnicodeParseErrorKind::SubtagTooLong)
        );
    }

    #[test]
    fn a_well_formed_subtag_the_grammar_stops_at_is_an_invalid_key() {
        assert_eq!(
            diagnose("-c1-abc", SubtagFailure::new(1)),
            UnicodeParseError::new(1, UnicodeParseErrorKind::InvalidKey)
        );
    }
}
