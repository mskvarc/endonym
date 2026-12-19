//! The error of a registry text that cannot be loaded.

use crate::{
    registry::{FieldName, ParseError},
    tag::{self, StructureError},
};
use core::{error::Error, fmt};

/// Why a text could not be loaded as the IANA Language Subtag Registry (RFC 5646 section 3.1) by [`OwnedRegistry::from_text`](crate::registry::OwnedRegistry::from_text), and the byte offset in the text where the defect is.
///
/// Not exhaustive, because a later release may tell more defects apart.
///
/// ```
/// use endonym::registry::{FieldName, LoadError, OwnedRegistry};
///
/// let text = "File-Date: 2026-11-30\n%%\nType: region\nSubtag: BU\nDescription: Burma\n";
/// let error = OwnedRegistry::from_text(text).err();
/// assert!(matches!(
///     error,
///     Some(LoadError::MissingField {
///         field: FieldName::Added,
///         offset: 25
///     })
/// ));
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum LoadError {
    /// The text breaks the record-jar format of RFC 5646 section 3.1.1, or a date is not a `full-date`.
    Syntax(ParseError),
    /// A record lacks a field its type requires (RFC 5646 sections 2.2.2 and 3.1.2); the offset is the record's.
    MissingField {
        /// The required field the record lacks, such as `Added` in a region record.
        field: FieldName,
        /// Byte offset of the record.
        offset: usize,
    },
    /// A field occurs again in a record that may hold it once (RFC 5646 section 3.1.2); the offset is the repeat's.
    RepeatedField {
        /// The field written a second time, such as `Added`.
        field: FieldName,
        /// Byte offset of the repeat.
        offset: usize,
    },
    /// A field stands in a record whose type RFC 5646 section 3.1.2 keeps it out of, such as `Prefix` in a language record, or `File-Date` after the first record.
    MisplacedField {
        /// The field that has no place in its record, such as `Prefix` in a language record.
        field: FieldName,
        /// Byte offset of the field.
        offset: usize,
    },
    /// A value is not a subtag or a tag of its field's kind; the offset is that of its defect.
    InvalidValue {
        /// The field whose value fails to parse, such as `Subtag` or `Preferred-Value`.
        field: FieldName,
        /// Byte offset of the defect.
        offset: usize,
        /// What makes the value no subtag or tag, its offset counted in the value.
        source: tag::ParseError,
    },
    /// A `Tag`, `Preferred-Value` or `Prefix` tag repeats a variant or a singleton, or has an extended language subtag in a reserved position (RFC 5646 sections 2.2.2, 2.2.5 and 2.2.6), so no valid tag is spelled so; section 3.1.8 makes a Prefix a valid tag. The offset is that of the defect.
    InvalidTag {
        /// The field that holds the tag, which is `Tag`, `Preferred-Value` or `Prefix`.
        field: FieldName,
        /// Byte offset of the defect.
        offset: usize,
        /// The defect, its offset counted in the tag.
        source: StructureError,
    },
    /// The `Prefix` of an extended language record is more than a primary language of two or three letters, so the record's subtag written after it is no extended language subtag. RFC 5646 section 2.2.2 rule 4 puts one right after the primary language, and the ABNF of section 2.1 gives one only to a language of two or three letters.
    InvalidExtlangPrefix {
        /// Byte offset of the prefix.
        offset: usize,
    },
    /// A date is a `full-date` that names no day of the calendar, such as `2005-02-30`.
    InvalidDate {
        /// The field that holds the date, which is `File-Date`, `Added` or `Deprecated`.
        field: FieldName,
        /// Byte offset of the date.
        offset: usize,
    },
    /// A `Type` value is not one of the seven RFC 5646 section 3.1.3 names.
    UnknownType {
        /// Byte offset of the value.
        offset: usize,
    },
    /// A `Scope` value is not one of the four RFC 5646 section 3.1.11 permits.
    UnknownScope {
        /// Byte offset of the value.
        offset: usize,
    },
    /// A range of subtags `a..c` whose ends differ in length or come in descending order (RFC 5646 section 3.1.1).
    InvalidRange {
        /// Byte offset of the range.
        offset: usize,
    },
    /// A subtag or tag that an earlier record already registers, alone or in a range.
    RegisteredTwice {
        /// Byte offset of the later record's subtag or tag.
        offset: usize,
    },
    /// The tag of a grandfathered record is not one of the 26 grandfathered tags, or the tag of a redundant record is a grandfathered or private use tag in place of a normal tag (RFC 5646 sections 2.2.8 and 3.4 item 17).
    MismatchedTagType {
        /// Byte offset of the tag.
        offset: usize,
    },
}

impl fmt::Display for LoadError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::Syntax(error) => fmt::Display::fmt(error, formatter),
            LoadError::MissingField { field, offset } => write!(formatter, "record at byte {offset} has no `{field}` field"),
            LoadError::RepeatedField { field, offset } => write!(formatter, "`{field}` field repeated at byte {offset}"),
            LoadError::MisplacedField { field, offset } => write!(formatter, "`{field}` field at byte {offset} does not belong in its record"),
            LoadError::InvalidValue { field, offset, .. } => write!(formatter, "invalid `{field}` value at byte {offset}"),
            LoadError::InvalidTag { field, offset, .. } => write!(formatter, "`{field}` tag at byte {offset} fails its structure check"),
            LoadError::InvalidExtlangPrefix { offset } => write!(formatter, "`Prefix` at byte {offset} cannot precede an extended language subtag"),
            LoadError::InvalidDate { field, offset } => write!(formatter, "`{field}` date at byte {offset} is no day of the calendar"),
            LoadError::UnknownType { offset } => write!(formatter, "unknown record type at byte {offset}"),
            LoadError::UnknownScope { offset } => write!(formatter, "unknown scope at byte {offset}"),
            LoadError::InvalidRange { offset } => write!(formatter, "invalid range of subtags at byte {offset}"),
            LoadError::RegisteredTwice { offset } => write!(formatter, "subtag or tag registered again at byte {offset}"),
            LoadError::MismatchedTagType { offset } => write!(formatter, "tag at byte {offset} does not fit its record type"),
        }
    }
}

// A syntax error stands for the load error, so its source is the load error's source, and a value or tag defect is the source itself.
impl Error for LoadError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            LoadError::Syntax(error) => error.source(),
            LoadError::InvalidValue { source, .. } => Some(source),
            LoadError::InvalidTag { source, .. } => Some(source),
            LoadError::MissingField { .. }
            | LoadError::RepeatedField { .. }
            | LoadError::MisplacedField { .. }
            | LoadError::InvalidExtlangPrefix { .. }
            | LoadError::InvalidDate { .. }
            | LoadError::UnknownType { .. }
            | LoadError::UnknownScope { .. }
            | LoadError::InvalidRange { .. }
            | LoadError::RegisteredTwice { .. }
            | LoadError::MismatchedTagType { .. } => None,
        }
    }
}

impl From<ParseError> for LoadError {
    fn from(error: ParseError) -> LoadError {
        LoadError::Syntax(error)
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        registry::{FieldName, LoadError},
        tag::LanguageTag,
    };
    use alloc::string::ToString;
    use core::error::Error;

    #[test]
    fn a_value_defect_is_the_source_and_other_defects_have_none() -> anyhow::Result<()> {
        let source = LanguageTag::<&str>::try_from("e_").err().ok_or_else(|| anyhow::anyhow!("e_ is malformed"))?;
        let invalid = LoadError::InvalidValue {
            field: FieldName::Subtag,
            offset: 40,
            source,
        };
        assert_eq!(invalid.to_string(), "invalid `Subtag` value at byte 40");
        assert_eq!(invalid.source().map(ToString::to_string), Some(source.to_string()));
        assert!(LoadError::UnknownType { offset: 3 }.source().is_none());
        Ok(())
    }

    #[test]
    fn messages_name_the_field_and_the_byte_offset() {
        assert_eq!(
            LoadError::MissingField {
                field: FieldName::PreferredValue,
                offset: 25
            }
            .to_string(),
            "record at byte 25 has no `Preferred-Value` field"
        );
        assert_eq!(LoadError::UnknownScope { offset: 7 }.to_string(), "unknown scope at byte 7");
    }
}
