//! The record of a primary language subtag.

#[cfg(feature = "bundled-registry")]
use crate::registry::{
    language_fields::LanguageFieldsRow,
    table_row::{RegistrationRow, SubtagsRow, row_subtags, row_value},
};
use crate::{
    registry::{
        FieldName,
        LoadError,
        SubtagRange,
        language_fields::{LanguageFields, language_field_accessors},
        record_reader::RecordReader,
        registration::{Registration, registration_accessors},
    },
    subtag::Language,
};

/// A record of type `language` (RFC 5646 sections 2.2.1 and 3.1.2), which holds a primary language subtag, or a range of them such as `qaa..qtz`, and what the registry says of it.
///
/// ```
/// use endonym::registry::{BundledRegistry, SubtagRegistry};
///
/// let registry = BundledRegistry;
/// let record = registry
///     .language("iw".parse()?)
///     .ok_or_else(|| anyhow::anyhow!("iw is a registered language"))?;
/// assert_eq!(record.preferred_value(), Some("he".parse()?));
/// assert_eq!(
///     record.deprecated().map(|date| date.to_string()).as_deref(),
///     Some("1989-01-01")
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LanguageRecord {
    /// The subtag from the `Subtag` field, or the range of subtags it spells, such as `de`, or the range `qaa..qtz`.
    subtags: SubtagRange<Language>,
    /// `Added`, `Deprecated`, `Description` and `Comments`.
    registration: Registration,
    /// The subtag from the `Preferred-Value` field that replaces this one, such as `he` for `iw`; `None` when the record has no such field.
    preferred_value: Option<Language>,
    /// `Suppress-Script`, `Macrolanguage` and `Scope`.
    language_fields: LanguageFields,
}

/// A language record of a table, with its subtags, its registration, its `Preferred-Value` and its language fields.
#[cfg(feature = "bundled-registry")]
pub(crate) type LanguageRow = (SubtagsRow, RegistrationRow, Option<&'static str>, LanguageFieldsRow);

impl LanguageRecord {
    /// The record a table row spells.
    #[cfg(feature = "bundled-registry")]
    pub(crate) const fn from_row(row: LanguageRow) -> LanguageRecord {
        let (subtags, registration, preferred_value, language_fields) = row;
        LanguageRecord {
            subtags: row_subtags!(Language, subtags),
            registration: Registration::from_row(registration),
            preferred_value: row_value!(Language, optional preferred_value),
            language_fields: LanguageFields::from_row(language_fields),
        }
    }

    /// The language record `reader` reads.
    ///
    /// # Errors
    ///
    /// A [`LoadError`] for a field the record lacks, holds twice or may not hold, or a value of the wrong kind.
    pub(crate) fn read(reader: &RecordReader<'_>) -> Result<LanguageRecord, LoadError> {
        reader.refuse(&[FieldName::Tag, FieldName::Prefix])?;
        Ok(LanguageRecord {
            subtags: reader.subtags()?,
            registration: Registration::read(reader)?,
            preferred_value: reader.value(FieldName::PreferredValue)?,
            language_fields: LanguageFields::read(reader)?,
        })
    }

    /// The subtag the record registers, or its range of subtags.
    #[must_use]
    pub const fn subtags(&self) -> SubtagRange<Language> {
        self.subtags
    }

    /// The primary language subtag that replaces this one (RFC 5646 section 3.1.7), such as `he` for `iw`; `None` when the record names none.
    #[must_use]
    pub const fn preferred_value(&self) -> Option<Language> {
        self.preferred_value
    }

    registration_accessors!();
    language_field_accessors!();
}

#[cfg(all(test, feature = "bundled-registry"))]
mod tests {
    use crate::registry::{LanguageRecord, Scope, record_reader::tests::reader};

    #[test]
    fn a_record_read_from_its_text_equals_its_table_row() -> anyhow::Result<()> {
        let text = "Type: language\nSubtag: iw\nDescription: Hebrew\nAdded: 2005-10-16\nDeprecated: 1989-01-01\nPreferred-Value: he\nSuppress-Script: Hebr\n";
        let read = LanguageRecord::read(&reader(text)?)?;
        let row = (
            ("iw", None),
            ((2005, 10, 16), Some((1989, 1, 1)), "Hebrew\n", ""),
            Some("he"),
            (Some("Hebr"), None, Scope::Individual),
        );
        assert_eq!(read, LanguageRecord::from_row(row));
        assert_eq!((read.preferred_value(), read.suppress_script()), (Some("he".parse()?), Some("Hebr".parse()?)));
        Ok(())
    }
}
