//! The error of a `-u-` extension that breaks the grammar of Unicode Technical Standard #35 section 3.2.

use crate::located_error::located_error;
use core::fmt;

located_error! {
    /// The first defect of a `-u-` extension (RFC 6067, with the grammar of Unicode Technical Standard #35 section 3.2), or of a text that is not one key, and the byte offset where it is.
    ///
    /// An extension read from a tag reports its offset in the tag.
    pub struct UnicodeParseError(UnicodeParseErrorKind),
    offset: "Byte offset of the defect: in the tag for an extension read from one, in the text otherwise.",
    moved_on,
    subtag_defects,
}

/// What makes a `-u-` extension, or a text that should be one key, break the grammar of Unicode Technical Standard #35 section 3.2.
///
/// Not exhaustive, because a later release may tell more defects apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum UnicodeParseErrorKind {
    /// The text is empty.
    Empty,
    /// A subtag has no characters, because the text starts or ends with `-` or holds `--`.
    EmptySubtag,
    /// A subtag has more than the eight characters every subtag is limited to.
    SubtagTooLong,
    /// A character other than an ASCII letter, an ASCII digit or `-`.
    InvalidCharacter(char),
    /// A subtag stands where only a key can and is not one. A key is a letter or a digit followed by a letter (`ukey = alphanum alpha`).
    ///
    /// Attributes and type subtags have three to eight characters, so in an extension every shorter subtag is a key; `c1` is not one, although RFC 6067 section 2.1 would take any two characters.
    InvalidKey,
}

impl fmt::Display for UnicodeParseErrorKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UnicodeParseErrorKind::Empty => formatter.write_str("empty input"),
            UnicodeParseErrorKind::EmptySubtag => formatter.write_str("empty subtag"),
            UnicodeParseErrorKind::SubtagTooLong => formatter.write_str("subtag longer than eight characters"),
            UnicodeParseErrorKind::InvalidCharacter(character) => write!(formatter, "invalid character '{}'", character.escape_debug()),
            UnicodeParseErrorKind::InvalidKey => formatter.write_str("invalid key"),
        }
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use crate::extension::{UnicodeParseError, UnicodeParseErrorKind};
    use std::string::ToString;

    #[test]
    fn messages_name_the_defect_and_its_byte_offset() {
        assert_eq!(
            UnicodeParseError::new(5, UnicodeParseErrorKind::InvalidKey).to_string(),
            "invalid key at byte 5"
        );
        assert_eq!(
            UnicodeParseError::new(1, UnicodeParseErrorKind::InvalidCharacter('_')).to_string(),
            "invalid character '_' at byte 1"
        );
    }

    #[test]
    fn an_offset_counted_in_the_subtags_moves_to_the_tag() {
        let error = UnicodeParseError::new(1, UnicodeParseErrorKind::InvalidKey).after(4);
        assert_eq!((error.offset(), error.kind()), (5, UnicodeParseErrorKind::InvalidKey));
        assert_eq!(
            UnicodeParseError::new(1, UnicodeParseErrorKind::InvalidKey).after(usize::MAX).offset(),
            usize::MAX
        );
    }
}
