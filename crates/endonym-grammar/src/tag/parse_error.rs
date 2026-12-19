//! The error of a text that is not a well-formed language tag or subtag.

use crate::{
    located_error::located_error,
    tag::{ExpectedSet, MAX_LENGTH},
};
use core::fmt;

located_error! {
    /// The first defect of a text that is not a well-formed language tag (RFC 5646 section 2.2.9) or subtag, and the byte offset where it is.
    pub struct ParseError(ParseErrorKind),
    offset: "Byte offset of the defect in the text.",
    subtag_defects,
}

/// What makes a text not a well-formed language tag or subtag.
///
/// Not exhaustive, because a later release may tell more defects apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ParseErrorKind {
    /// The text is empty.
    Empty,
    /// A subtag has no characters, because the text starts or ends with `-` or holds `--`.
    EmptySubtag,
    /// A subtag has more than the eight characters every subtag is limited to.
    SubtagTooLong,
    /// A character other than an ASCII letter, an ASCII digit or `-`.
    InvalidCharacter(char),
    /// A well-formed subtag in a position where the grammar accepts none of its shape.
    Misplaced {
        /// What the grammar would have accepted at the offset.
        expected: ExpectedSet,
    },
    /// A fourth extended language subtag; the grammar has room for three.
    TooManyExtlangs,
    /// An extension singleton with no subtags after it.
    EmptyExtension,
    /// A private use `x` with no subtags after it.
    EmptyPrivateUse,
    /// The text is longer than [`MAX_LENGTH`] bytes; the offset is the first byte past the limit.
    ///
    /// The length is checked before anything else, so a text past the limit reports this whatever else is wrong with it, and the offset can fall inside a character.
    TooLong,
}

impl fmt::Display for ParseErrorKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseErrorKind::Empty => formatter.write_str("empty input"),
            ParseErrorKind::EmptySubtag => formatter.write_str("empty subtag"),
            ParseErrorKind::SubtagTooLong => formatter.write_str("subtag longer than eight characters"),
            ParseErrorKind::InvalidCharacter(character) => write!(formatter, "invalid character '{}'", character.escape_debug()),
            ParseErrorKind::Misplaced { expected } => write!(formatter, "expected {expected}"),
            ParseErrorKind::TooManyExtlangs => formatter.write_str("fourth extended language subtag"),
            ParseErrorKind::EmptyExtension => formatter.write_str("extension without subtags"),
            ParseErrorKind::EmptyPrivateUse => formatter.write_str("private use section without subtags"),
            ParseErrorKind::TooLong => write!(formatter, "input past the {MAX_LENGTH}-byte limit"),
        }
    }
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
