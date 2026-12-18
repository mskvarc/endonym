//! The record of a variant subtag.

#[cfg(feature = "bundled-registry")]
use crate::registry::table_row::{RegistrationRow, SubtagsRow, row_subtags, row_value};
use crate::{
    registry::{
        FieldName,
        LoadError,
        SubtagRange,
        record_reader::RecordReader,
        registration::{Registration, registration_accessors},
    },
    subtag::Variant,
    tag::LanguageTag,
};
use alloc::borrow::Cow;

/// A record of type `variant` (RFC 5646 sections 2.2.5 and 3.1.2), which holds a variant subtag and what the registry says of it, its prefixes among it.
///
/// ```
/// use endonym::registry::{BundledRegistry, SubtagRegistry};
///
/// let registry = BundledRegistry;
/// let record = registry
///     .variant("1994".parse()?)
///     .ok_or_else(|| anyhow::anyhow!("1994 is a registered variant"))?;
/// assert_eq!(
///     record.prefixes(),
///     [
///         "sl-rozaj",
///         "sl-rozaj-biske",
///         "sl-rozaj-njiva",
///         "sl-rozaj-osojs",
///         "sl-rozaj-solba"
///     ]
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct VariantRecord {
    /// The subtag from the `Subtag` field, or the range of subtags it spells, such as `1994`.
    subtags: SubtagRange<Variant>,
    /// `Added`, `Deprecated`, `Description` and `Comments`.
    registration: Registration,
    /// The subtag from the `Preferred-Value` field that replaces this one, such as `alalc97` for `heploc`; `None` when the record has no such field.
    preferred_value: Option<Variant>,
    /// The `Prefix` fields, in registry order, borrowed from a bundled table and owned when loaded.
    prefixes: Cow<'static, [LanguageTag]>,
}

/// A variant record of a table, with its subtags, its registration, its `Preferred-Value` and its prefixes.
#[cfg(feature = "bundled-registry")]
pub(crate) type VariantRow = (SubtagsRow, RegistrationRow, Option<&'static str>, &'static [LanguageTag]);

impl VariantRecord {
    /// The record a table row spells.
    #[cfg(feature = "bundled-registry")]
    pub(crate) const fn from_row(row: VariantRow) -> VariantRecord {
        let (subtags, registration, preferred_value, prefixes) = row;
        VariantRecord {
            subtags: row_subtags!(Variant, subtags),
            registration: Registration::from_row(registration),
            preferred_value: row_value!(Variant, optional preferred_value),
            prefixes: Cow::Borrowed(prefixes),
        }
    }

    /// The variant record `reader` reads.
    ///
    /// # Errors
    ///
    /// A [`LoadError`] for a field the record lacks, holds twice or may not hold, or a value of the wrong kind.
    pub(crate) fn read(reader: &RecordReader<'_>) -> Result<VariantRecord, LoadError> {
        reader.refuse(&[FieldName::Tag, FieldName::SuppressScript, FieldName::Macrolanguage, FieldName::Scope])?;
        Ok(VariantRecord {
            subtags: reader.subtags()?,
            registration: Registration::read(reader)?,
            preferred_value: reader.value(FieldName::PreferredValue)?,
            prefixes: Cow::Owned(reader.tags(FieldName::Prefix)?),
        })
    }

    /// The subtag the record registers, or its range of subtags.
    #[must_use]
    pub const fn subtags(&self) -> SubtagRange<Variant> {
        self.subtags
    }

    /// The variant subtag that replaces this one (RFC 5646 section 3.1.7); `None` when the record names none.
    #[must_use]
    pub const fn preferred_value(&self) -> Option<Variant> {
        self.preferred_value
    }

    /// The tags the variant is recommended after (RFC 5646 section 3.1.8), in registry order; empty when it is recommended with any.
    ///
    /// A tag with the variant should match one of them under extended filtering (RFC 4647 section 3.3.2) and hold each of its subtags before the variant; [`advise`](crate::registry::advise) reports one that does not.
    #[must_use]
    pub fn prefixes(&self) -> &[LanguageTag] {
        &self.prefixes
    }

    registration_accessors!();
}

#[cfg(all(test, feature = "bundled-registry"))]
mod tests {
    use crate::{
        registry::{VariantRecord, record_reader::tests::reader, table_row::tag},
        tag::{LanguageTag, TagKind},
    };

    /// The prefixes of the variant `biske`.
    static PREFIXES: [LanguageTag; 1] = [tag(("sl-rozaj", TagKind::Normal, [2, 2, 2, 2, 8, 8]))];

    #[test]
    fn a_record_read_from_its_text_equals_its_table_row() -> anyhow::Result<()> {
        let text = "Type: variant\nSubtag: biske\nDescription: The San Giorgio dialect of Resian\nAdded: 2007-07-05\nPrefix: sl-rozaj\n";
        let read = VariantRecord::read(&reader(text)?)?;
        let row = (
            ("biske", None),
            ((2007, 7, 5), None, "The San Giorgio dialect of Resian\n", ""),
            None,
            PREFIXES.as_slice(),
        );
        assert_eq!(read, VariantRecord::from_row(row));
        assert_eq!(read.prefixes().len(), 1);
        Ok(())
    }
}
