//! The error of a text that is not a well-formed language tag or subtag.

use crate::{
    located_error::located_error,
    tag::{ExpectedSet, MAX_LENGTH},
};
use derive_more::Display;

located_error! {
    /// The first defect of a text that is not a well-formed language tag (RFC 5646 section 2.2.9) or subtag, and the byte offset where it is.
    pub struct ParseError(ParseErrorKind),
    offset: "Byte offset of the defect in the text.",
    subtag_defects,
}

/// What makes a text not a well-formed language tag or subtag.
///
/// Not exhaustive, because a later release may tell more defects apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Display)]
#[non_exhaustive]
pub enum ParseErrorKind {
    /// The text is empty.
    #[display("empty input")]
    Empty,
    /// A subtag has no characters, because the text starts or ends with `-` or holds `--`.
    #[display("empty subtag")]
    EmptySubtag,
    /// A subtag has more than the eight characters every subtag is limited to.
    #[display("subtag longer than eight characters")]
    SubtagTooLong,
    /// A character other than an ASCII letter, an ASCII digit or `-`.
    #[display("invalid character '{}'", _0.escape_debug())]
    InvalidCharacter(char),
    /// A well-formed subtag in a position where the grammar accepts none of its shape.
    #[display("expected {expected}")]
    Misplaced {
        /// What the grammar would have accepted at the offset.
        expected: ExpectedSet,
    },
    /// A fourth extended language subtag; the grammar has room for three.
    #[display("fourth extended language subtag")]
    TooManyExtlangs,
    /// An extension singleton with no subtags after it.
    #[display("extension without subtags")]
    EmptyExtension,
    /// A private use `x` with no subtags after it.
    #[display("private use section without subtags")]
    EmptyPrivateUse,
    /// The text is longer than [`MAX_LENGTH`] bytes; the offset is the first byte past the limit.
    ///
    /// The length is checked before anything else, so a text past the limit reports this whatever else is wrong with it, and the offset can fall inside a character.
    #[display("input past the {}-byte limit", MAX_LENGTH)]
    TooLong,
}

#[cfg(test)]
mod tests {
    extern crate std;

    use crate::tag::{Expected, ExpectedSet, ParseError, ParseErrorKind};
    use std::string::ToString;

    #[test]
    fn messages_name_the_defect_and_its_byte_offset() {
        assert_eq!(
            ParseError::new(2, ParseErrorKind::InvalidCharacter('_')).to_string(),
            "invalid character '_' at byte 2"
        );
        assert_eq!(ParseError::new(3, ParseErrorKind::EmptySubtag).to_string(), "empty subtag at byte 3");
        assert_eq!(
            ParseError::new(65_535, ParseErrorKind::TooLong).to_string(),
            "input past the 65535-byte limit at byte 65535"
        );
    }

    #[test]
    fn a_misplaced_subtag_lists_what_was_expected() {
        let expected: ExpectedSet = [Expected::Language, Expected::PrivateUse].into_iter().collect();
        assert_eq!(
            ParseError::new(0, ParseErrorKind::Misplaced { expected }).to_string(),
            "expected a language subtag or the private use singleton `x` at byte 0"
        );
    }
}
