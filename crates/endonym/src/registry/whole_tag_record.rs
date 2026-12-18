//! The record of a grandfathered or redundant tag.

#[cfg(feature = "bundled-registry")]
use crate::registry::table_row::{RegistrationRow, TagRow, optional_tag, tag};
use crate::{
    registry::{
        FieldName,
        LoadError,
        lookup_order::sorted_without_overlap,
        record_reader::RecordReader,
        record_type::RecordType,
        registration::{Registration, registration_accessors},
    },
    tag::{LanguageTag, TagKey},
};
use alloc::vec::Vec;

/// A record of type `grandfathered` or `redundant` (RFC 5646 sections 2.2.8 and 3.1.2), which holds a whole tag registered under RFC 3066 and what the registry says of it.
///
/// A grandfathered tag is one of the 26 [`Grandfathered`](crate::tag::Grandfathered) tags; a redundant tag is a normal tag that the registry's subtags compose, such as `zh-Hant` (RFC 5646 section 3.4 item 17). The tag's [`kind`](LanguageTag::kind) tells the two apart.
///
/// ```
/// use endonym::{
///     registry::{BundledRegistry, SubtagRegistry},
///     tag::TagKey,
/// };
///
/// let registry = BundledRegistry;
/// let record = registry.whole_tag(TagKey::new("i-klingon"));
/// assert_eq!(
///     record
///         .and_then(|record| record.preferred_value())
///         .map(|tag| tag.as_str()),
///     Some("tlh")
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct WholeTagRecord {
    /// The registered tag from the `Tag` field, as the registry spells it, such as `i-klingon` or `zh-Hant`.
    tag: LanguageTag,
    /// `Added`, `Deprecated`, `Description` and `Comments`.
    registration: Registration,
    /// The tag from the `Preferred-Value` field that replaces this one; `None` when the record has no such field.
    preferred_value: Option<LanguageTag>,
}

/// A grandfathered or redundant record of a table, with its tag, its registration and its `Preferred-Value`.
#[cfg(feature = "bundled-registry")]
pub(crate) type WholeTagRow = (TagRow, RegistrationRow, Option<TagRow>);

impl WholeTagRecord {
    /// The record a table row spells.
    #[cfg(feature = "bundled-registry")]
    pub(crate) const fn from_row(row: WholeTagRow) -> WholeTagRecord {
        let (whole_tag, registration, preferred_value) = row;
        WholeTagRecord {
            tag: tag(whole_tag),
            registration: Registration::from_row(registration),
            preferred_value: optional_tag(preferred_value),
        }
    }

    /// The record of type `record_type`, grandfathered or redundant, that `reader` reads.
    ///
    /// # Errors
    ///
    /// A [`LoadError`] for a field the record lacks, holds twice or may not hold, a value of the wrong kind, or a tag that does not fit `record_type`.
    pub(crate) fn read(reader: &RecordReader<'_>, record_type: RecordType) -> Result<WholeTagRecord, LoadError> {
        reader.refuse(&[
            FieldName::Subtag,
            FieldName::Prefix,
            FieldName::SuppressScript,
            FieldName::Macrolanguage,
            FieldName::Scope,
        ])?;
        let tag: LanguageTag = reader.required_value(FieldName::Tag)?;
        let fits = if record_type == RecordType::Grandfathered {
            tag.kind().is_grandfathered()
        } else {
            tag.kind().is_normal()
        };
        if !fits {
            return Err(LoadError::MismatchedTagType {
                offset: reader.required(FieldName::Tag)?.body().offset(),
            });
        }
        Ok(WholeTagRecord {
            tag,
            registration: Registration::read(reader)?,
            preferred_value: reader.value(FieldName::PreferredValue)?,
        })
    }

    /// The tag the record registers, as the registry spells it, such as `i-klingon` or `zh-Hant`.
    #[must_use]
    pub const fn tag(&self) -> &LanguageTag {
        &self.tag
    }

    /// The tag that replaces this one (RFC 5646 section 3.1.7), such as `tlh` for `i-klingon` or `cmn-Hans` for `zh-cmn-Hans`; `None` when the record names none.
    #[must_use]
    pub const fn preferred_value(&self) -> Option<&LanguageTag> {
        self.preferred_value.as_ref()
    }

    registration_accessors!();
}

/// `records`, each with the byte offset of its tag in the registry, in the order of their tags' [`TagKey`].
///
/// # Errors
///
/// [`LoadError::RegisteredTwice`] at the later of two records of one tag.
pub(crate) fn into_lookup_order(records: Vec<(WholeTagRecord, usize)>) -> Result<Vec<WholeTagRecord>, LoadError> {
    sorted_without_overlap(records, |left, right| key(left).cmp(key(right)), |previous, next| key(previous) == key(next))
}

/// The key a whole tag record is ordered and found by.
fn key(record: &WholeTagRecord) -> &TagKey {
    TagKey::new(record.tag.as_str())
}

/// The record of `records` whose tag is `tag`, compared regardless of case; `records` is in the order [`into_lookup_order`] gives, and no tag is in two records.
pub(crate) fn find<'r>(records: &'r [WholeTagRecord], tag: &TagKey) -> Option<&'r WholeTagRecord> {
    records
        .binary_search_by(|record| key(record).cmp(tag))
        .ok()
        .and_then(|index| records.get(index))
}

#[cfg(test)]
mod tests {
    use crate::registry::{LoadError, WholeTagRecord, record_reader::tests::reader, record_type::RecordType, whole_tag_record::into_lookup_order};
    #[cfg(feature = "bundled-registry")]
    use crate::tag::{Grandfathered, TagKind};
    use alloc::vec::Vec;

    #[cfg(feature = "bundled-registry")]
    #[test]
    fn a_record_read_from_its_text_equals_its_table_row() -> anyhow::Result<()> {
        let text = "Type: grandfathered\nTag: i-klingon\nDescription: Klingon\nAdded: 1999-05-26\nDeprecated: 2004-02-24\nPreferred-Value: tlh\n";
        let read = WholeTagRecord::read(&reader(text)?, RecordType::Grandfathered)?;
        let row = (
            ("i-klingon", TagKind::Grandfathered(Grandfathered::IKlingon), [0; 6]),
            ((1999, 5, 26), Some((2004, 2, 24)), "Klingon\n", ""),
            Some(("tlh", TagKind::Normal, [3, 3, 3, 3, 3, 3])),
        );
        assert_eq!(read, WholeTagRecord::from_row(row));
        Ok(())
    }

    #[test]
    fn whole_tags_are_ordered_regardless_of_case_and_a_repeat_refused() -> anyhow::Result<()> {
        let record = |text: &str| -> anyhow::Result<WholeTagRecord> { Ok(WholeTagRecord::read(&reader(text)?, RecordType::Redundant)?) };
        let traditional = "Tag: zh-Hant\nDescription: Chinese\nAdded: 2003-05-30\n";
        let simplified = "Tag: ZH-hans\nDescription: Chinese\nAdded: 2003-05-30\n";
        let ordered = into_lookup_order(Vec::from([(record(traditional)?, 1), (record(simplified)?, 2)]))?;
        let tags: Vec<&str> = ordered.iter().map(|record| record.tag().as_str()).collect();
        assert_eq!(tags, ["ZH-hans", "zh-Hant"]);
        let repeated = into_lookup_order(Vec::from([(record(simplified)?, 1), (record(simplified)?, 9)]));
        assert!(matches!(repeated, Err(LoadError::RegisteredTwice { offset: 9 })));
        Ok(())
    }
}
