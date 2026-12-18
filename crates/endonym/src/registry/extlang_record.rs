//! The record of an extended language subtag.

#[cfg(feature = "bundled-registry")]
use crate::registry::{
    language_fields::LanguageFieldsRow,
    table_row::{RegistrationRow, SubtagsRow, TagRow, row_subtags, row_value, tag},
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
    subtag::{Extlang, Language},
    tag::{LanguageTag, ParseError, TagText},
};
use smol_str::SmolStrBuilder;

/// A record of type `extlang` (RFC 5646 sections 2.2.2 and 3.1.2), which holds an extended language subtag, such as the `yue` of `zh-yue`, and what the registry says of it.
///
/// ```
/// use endonym::registry::{BundledRegistry, SubtagRegistry};
///
/// let registry = BundledRegistry;
/// let record = registry
///     .extlang("yue".parse()?)
///     .ok_or_else(|| anyhow::anyhow!("yue is a registered extended language"))?;
/// assert_eq!(record.prefix().as_str(), "zh");
/// assert_eq!(record.preferred_value(), "yue");
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ExtlangRecord {
    /// The subtag from the `Subtag` field, or the range of subtags it spells, such as `yue`.
    subtags: SubtagRange<Extlang>,
    /// `Added`, `Deprecated`, `Description` and `Comments`.
    registration: Registration,
    /// `Preferred-Value`, which RFC 5646 section 2.2.2 rule 3 requires.
    preferred_value: Language,
    /// `Prefix`, of which RFC 5646 section 2.2.2 rule 2 requires exactly one.
    prefix: LanguageTag,
    /// `Suppress-Script`, `Macrolanguage` and `Scope`.
    language_fields: LanguageFields,
}

/// An extended language record of a table, with its subtags, its registration, its `Preferred-Value`, its `Prefix` and its language fields.
#[cfg(feature = "bundled-registry")]
pub(crate) type ExtlangRow = (SubtagsRow, RegistrationRow, &'static str, TagRow, LanguageFieldsRow);

impl ExtlangRecord {
    /// The record a table row spells.
    #[cfg(feature = "bundled-registry")]
    pub(crate) const fn from_row(row: ExtlangRow) -> ExtlangRecord {
        let (subtags, registration, preferred_value, prefix, language_fields) = row;
        ExtlangRecord {
            subtags: row_subtags!(Extlang, subtags),
            registration: Registration::from_row(registration),
            preferred_value: row_value!(Language, preferred_value),
            prefix: tag(prefix),
            language_fields: LanguageFields::from_row(language_fields),
        }
    }

    /// The extended language record `reader` reads.
    ///
    /// # Errors
    ///
    /// A [`LoadError`] for a field the record lacks, holds twice or may not hold, a value of the wrong kind, or a `Prefix` no extended language subtag can follow.
    pub(crate) fn read(reader: &RecordReader<'_>) -> Result<ExtlangRecord, LoadError> {
        reader.refuse(&[FieldName::Tag])?;
        let subtags: SubtagRange<Extlang> = reader.subtags()?;
        let registration = Registration::read(reader)?;
        let preferred_value = reader.required_value(FieldName::PreferredValue)?;
        let prefix: LanguageTag = reader.exactly_one_value(FieldName::Prefix)?;
        // RFC 5646 section 2.2.2 rule 4 puts an extended language subtag right after the primary language, and the ABNF of section 2.1 gives one only to a primary language of two or three letters, so the subtag written after its Prefix must read as that tag's one extended language subtag.
        let extlang = subtags.first();
        if !prefixed(prefix.as_str(), extlang.as_str()).is_ok_and(|tag| tag.extlangs().eq([extlang])) {
            return Err(LoadError::InvalidExtlangPrefix {
                offset: reader.exactly_one(FieldName::Prefix)?.body().offset(),
            });
        }
        Ok(ExtlangRecord {
            subtags,
            registration,
            preferred_value,
            prefix,
            language_fields: LanguageFields::read(reader)?,
        })
    }

    /// The subtag the record registers, or its range of subtags.
    #[must_use]
    pub const fn subtags(&self) -> SubtagRange<Extlang> {
        self.subtags
    }

    /// The primary language subtag the extended language subtag stands for, which RFC 5646 section 2.2.2 makes identical to it and recommends in its place, such as `yue` for the `yue` of `zh-yue`.
    #[must_use]
    pub const fn preferred_value(&self) -> Language {
        self.preferred_value
    }

    /// The tag the extended language subtag follows (RFC 5646 sections 2.2.2 and 3.1.8), which is its primary language, such as `zh` for `yue`.
    #[must_use]
    pub const fn prefix(&self) -> &LanguageTag {
        &self.prefix
    }

    registration_accessors!();
    language_field_accessors!();
}

/// The tag written as `prefix`, the `Prefix` of an extended language record, then `rest`, the text of a tag that opens with that record's subtag, parsed for its layout.
///
/// # Errors
///
/// The [`ParseError`] of the text written when it is no well-formed tag.
pub(crate) fn prefixed(prefix: &str, rest: &str) -> Result<LanguageTag, ParseError> {
    let mut text = SmolStrBuilder::new();
    text.push_str(prefix);
    text.push('-');
    text.push_str(rest);
    LanguageTag::parse(TagText(text.finish())).map_err(|rejected| rejected.error())
}

#[cfg(all(test, feature = "bundled-registry"))]
mod tests {
    use crate::{
        registry::{ExtlangRecord, Scope, record_reader::tests::reader},
        tag::TagKind,
    };

    #[test]
    fn a_record_read_from_its_text_equals_its_table_row() -> anyhow::Result<()> {
        let text = "Type: extlang\nSubtag: yue\nDescription: Yue Chinese\nDescription: Cantonese\nAdded: 2009-07-29\nPreferred-Value: yue\nPrefix: zh\nMacrolanguage: zh\n";
        let read = ExtlangRecord::read(&reader(text)?)?;
        let row = (
            ("yue", None),
            ((2009, 7, 29), None, "Yue Chinese\nCantonese\n", ""),
            "yue",
            ("zh", TagKind::Normal, [2, 2, 2, 2, 2, 2]),
            (None, Some("zh"), Scope::Individual),
        );
        assert_eq!(read, ExtlangRecord::from_row(row));
        assert_eq!(read.macrolanguage(), Some("zh".parse()?));
        Ok(())
    }
}
