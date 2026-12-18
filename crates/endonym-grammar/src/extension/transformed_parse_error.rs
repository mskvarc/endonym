//! The error of a `-t-` extension that breaks the grammar of RFC 6497 section 2.2.

use crate::located_error::located_error;
use derive_more::Display;

located_error! {
    /// The first defect of a `-t-` extension (RFC 6497 section 2.2), or of a text that is not one field separator, and the byte offset where it is.
    ///
    /// An extension read from a tag reports its offset in the tag.
    pub struct TransformedParseError(TransformedParseErrorKind),
    offset: "Byte offset of the defect: in the tag for an extension read from one, in the text otherwise.",
    moved_on,
    subtag_defects,
}

/// What makes a `-t-` extension, or a text that should be one field separator, break the grammar of RFC 6497 section 2.2.
///
/// Not exhaustive, because a later release may tell more defects apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Display)]
#[non_exhaustive]
pub enum TransformedParseErrorKind {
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
    /// A subtag of one or two characters stands where only a field separator can and is not one. A field separator is a letter followed by a digit (`fsep = ALPHA DIGIT`).
    ///
    /// The subtags of a field have three to eight characters, and the source language has its two-character subtags only as its language and its region, so every other subtag that short is a field separator.
    #[display("invalid field separator")]
    InvalidFieldSeparator,
    /// A subtag of three to eight characters continues neither the source language nor a field. The source language is a language subtag followed by an optional script, an optional region and variants, in that order, and a field subtag follows a field separator.
    #[display("subtag that fits neither the source language nor a field")]
    MisplacedSubtag,
    /// A field separator has no subtags after it; the offset is the separator's.
    #[display("field separator without subtags")]
    EmptyField,
    /// A field separator repeats an earlier one, which RFC 6497 section 2.2 forbids; the offset is the repeat's.
    #[display("repeated field separator")]
    DuplicateFieldSeparator,
}

#[cfg(test)]
mod tests {
    extern crate std;

    use crate::extension::{TransformedParseError, TransformedParseErrorKind};
    use std::string::ToString;

    #[test]
    fn messages_name_the_defect_and_its_byte_offset() {
        assert_eq!(
            TransformedParseError::new(5, TransformedParseErrorKind::EmptyField).to_string(),
            "field separator without subtags at byte 5"
        );
        assert_eq!(
            TransformedParseError::new(18, TransformedParseErrorKind::DuplicateFieldSeparator).to_string(),
            "repeated field separator at byte 18"
        );
    }

    #[test]
    fn an_offset_counted_in_the_subtags_moves_to_the_tag() {
        let error = TransformedParseError::new(1, TransformedParseErrorKind::EmptyField).after(4);
        assert_eq!((error.offset(), error.kind()), (5, TransformedParseErrorKind::EmptyField));
    }
}
