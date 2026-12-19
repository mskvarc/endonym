//! The error of a text that is not a well-formed language range.

use crate::located_error::located_error;
use core::fmt;

located_error! {
    /// The first defect of a text that is not a basic (RFC 4647 section 2.1) or extended (section 2.2) language range, and the byte offset where it is.
    pub struct ParseError(ParseErrorKind),
    offset: "Byte offset of the defect in the text.",
    subtag_defects,
}

/// What makes a text not a well-formed language range.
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
    /// A character other than an ASCII letter, an ASCII digit or `-`, or a `*` inside a subtag of other characters.
    InvalidCharacter(char),
    /// The first subtag, which holds letters only or is `*`, holds a digit; the offset is the start of the subtag.
    DigitInFirstSubtag,
    /// A `*` in a basic range that is not the whole range; only an extended range takes `*` among other subtags.
    MisplacedWildcard,
}

impl fmt::Display for ParseErrorKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseErrorKind::Empty => formatter.write_str("empty input"),
            ParseErrorKind::EmptySubtag => formatter.write_str("empty subtag"),
            ParseErrorKind::SubtagTooLong => formatter.write_str("subtag longer than eight characters"),
            ParseErrorKind::InvalidCharacter(character) => write!(formatter, "invalid character '{}'", character.escape_debug()),
            ParseErrorKind::DigitInFirstSubtag => formatter.write_str("digit in the first subtag"),
            ParseErrorKind::MisplacedWildcard => formatter.write_str("wildcard in a basic range of more than one subtag"),
        }
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use crate::range::{ParseError, ParseErrorKind};
    use std::string::ToString;

    #[test]
    fn messages_name_the_defect_and_its_byte_offset() {
        assert_eq!(
            ParseError::new(2, ParseErrorKind::InvalidCharacter('_')).to_string(),
            "invalid character '_' at byte 2"
        );
        assert_eq!(
            ParseError::new(0, ParseErrorKind::DigitInFirstSubtag).to_string(),
            "digit in the first subtag at byte 0"
        );
        assert_eq!(
            ParseError::new(3, ParseErrorKind::MisplacedWildcard).to_string(),
            "wildcard in a basic range of more than one subtag at byte 3"
        );
    }
}
