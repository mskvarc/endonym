//! The error of a text that breaks the record-jar format of the IANA Language Subtag Registry.

use crate::located_error::located_error;
use derive_more::Display;

located_error! {
    /// The first defect of a text that is not in the record-jar format of RFC 5646 section 3.1.1, or of a date that is not a `full-date`, and the byte offset where it is.
    pub struct ParseError(ParseErrorKind),
    offset: "Byte offset of the defect in the text.",
    moved_on,
}

/// What makes a text break the record-jar format of RFC 5646 section 3.1.1, or a date the `full-date` of RFC 3339.
///
/// Not exhaustive, because a later release may tell more defects apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Display)]
#[non_exhaustive]
pub enum ParseErrorKind {
    /// The text is empty; a registry holds at least one record.
    #[display("empty input")]
    Empty,
    /// A line is empty or holds only spaces, where a field, a record separator or the end of the text belongs.
    #[display("blank line")]
    BlankLine,
    /// A line starts with a space, which continues the field before it, but no field comes before it in its record.
    #[display("folded line that continues no field")]
    MisplacedContinuation,
    /// A line does not start with a field name, which is letters, digits and `-`, starting and ending with a letter or a digit.
    #[display("invalid field name")]
    InvalidFieldName,
    /// A field name is not followed by `:`, after any spaces.
    #[display("field name without a colon")]
    MissingFieldSeparator,
    /// A character no field holds, which is a control character below U+0020 other than the line end.
    #[display("invalid character '{}'", _0.escape_debug())]
    InvalidCharacter(char),
    /// A line ends with a space, and no folded line follows to continue it.
    #[display("space at the end of a line")]
    TrailingSpace,
    /// The text ends inside a field, because its last line has no line end.
    #[display("missing line end")]
    MissingLineEnd,
    /// A record has no field, because the text starts with a record separator, two separators follow each other, or one ends the text.
    #[display("record without fields")]
    EmptyRecord,
    /// A line starts with the record separator `%%` and holds more than it.
    #[display("record separator followed by other characters")]
    MalformedSeparator,
    /// A date is not a `full-date` of RFC 3339 section 5.6, which is four digits, `-`, two digits, `-` and two digits. The offset is the start of the part that breaks it.
    #[display("invalid date")]
    InvalidDate,
}

#[cfg(test)]
mod tests {
    extern crate std;

    use crate::record_jar::{ParseError, ParseErrorKind};
    use std::string::ToString;

    #[test]
    fn messages_name_the_defect_and_its_byte_offset() {
        assert_eq!(
            ParseError::new(3, ParseErrorKind::TrailingSpace).to_string(),
            "space at the end of a line at byte 3"
        );
        assert_eq!(
            ParseError::new(7, ParseErrorKind::InvalidCharacter('\t')).to_string(),
            "invalid character '\\t' at byte 7"
        );
        assert_eq!(ParseError::new(0, ParseErrorKind::EmptyRecord).to_string(), "record without fields at byte 0");
    }
}
