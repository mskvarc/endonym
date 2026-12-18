//! The error of a text that is not a well-formed language range.

use crate::located_error::located_error;
use derive_more::Display;

located_error! {
    /// The first defect of a text that is not a basic (RFC 4647 section 2.1) or extended (section 2.2) language range, and the byte offset where it is.
    pub struct ParseError(ParseErrorKind),
    offset: "Byte offset of the defect in the text.",
    subtag_defects,
}

/// What makes a text not a well-formed language range.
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
    /// A character other than an ASCII letter, an ASCII digit or `-`, or a `*` inside a subtag of other characters.
    #[display("invalid character '{}'", _0.escape_debug())]
    InvalidCharacter(char),
    /// The first subtag, which holds letters only or is `*`, holds a digit; the offset is the start of the subtag.
    #[display("digit in the first subtag")]
    DigitInFirstSubtag,
    /// A `*` in a basic range that is not the whole range; only an extended range takes `*` among other subtags.
    #[display("wildcard in a basic range of more than one subtag")]
    MisplacedWildcard,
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
