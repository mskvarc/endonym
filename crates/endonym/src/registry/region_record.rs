//! The record of a region subtag.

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
    subtag::Region,
};

/// A record of type `region` (RFC 5646 sections 2.2.4 and 3.1.2), which holds a region subtag, or a range of them such as `QM..QZ`, and what the registry says of it.
///
/// ```
/// use endonym::registry::{BundledRegistry, SubtagRegistry};
///
/// let registry = BundledRegistry;
/// let burma = registry.region("BU".parse()?);
/// assert_eq!(
///     burma.and_then(|record| record.preferred_value()),
///     Some("MM".parse()?)
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RegionRecord {
    /// The subtag from the `Subtag` field, or the range of subtags it spells, such as `DE`, or the range `QM..QZ`.
    subtags: SubtagRange<Region>,
    /// `Added`, `Deprecated`, `Description` and `Comments`.
    registration: Registration,
    /// The subtag from the `Preferred-Value` field that replaces this one, such as `MM` for `BU`; `None` when the record has no such field.
    preferred_value: Option<Region>,
}

/// A region record of a table, with its subtags, its registration and its `Preferred-Value`.
#[cfg(feature = "bundled-registry")]
pub(crate) type RegionRow = (SubtagsRow, RegistrationRow, Option<&'static str>);

impl RegionRecord {
    /// The record a table row spells.
    #[cfg(feature = "bundled-registry")]
    pub(crate) const fn from_row(row: RegionRow) -> RegionRecord {
        let (subtags, registration, preferred_value) = row;
        RegionRecord {
            subtags: row_subtags!(Region, subtags),
            registration: Registration::from_row(registration),
            preferred_value: row_value!(Region, optional preferred_value),
        }
    }

    /// The region record `reader` reads.
    ///
    /// # Errors
    ///
    /// A [`LoadError`] for a field the record lacks, holds twice or may not hold, or a value of the wrong kind.
    pub(crate) fn read(reader: &RecordReader<'_>) -> Result<RegionRecord, LoadError> {
        reader.refuse(&FieldName::NOT_IN_SCRIPT_OR_REGION)?;
        Ok(RegionRecord {
            subtags: reader.subtags()?,
            registration: Registration::read(reader)?,
            preferred_value: reader.value(FieldName::PreferredValue)?,
        })
    }

    /// The subtag the record registers, or its range of subtags.
    #[must_use]
    pub const fn subtags(&self) -> SubtagRange<Region> {
        self.subtags
    }

    /// The region subtag that replaces this one (RFC 5646 section 3.1.7), such as `MM` for `BU`; `None` when the record names none.
    ///
    /// The replacement of a region may not mean exactly what it replaced, as when two countries unite.
    #[must_use]
    pub const fn preferred_value(&self) -> Option<Region> {
        self.preferred_value
    }

    registration_accessors!();
}

#[cfg(all(test, feature = "bundled-registry"))]
mod tests {
    use crate::registry::{RegionRecord, record_reader::tests::reader};

    #[test]
    fn a_range_record_read_from_its_text_equals_its_table_row() -> anyhow::Result<()> {
        let read = RegionRecord::read(&reader("Type: region\nSubtag: QM..QZ\nDescription: Private use\nAdded: 2005-10-16\n")?)?;
        assert_eq!(
            read,
            RegionRecord::from_row((("QM", Some("QZ")), ((2005, 10, 16), None, "Private use\n", ""), None))
        );
        assert_eq!(read.subtags().last(), "QZ");
        Ok(())
    }
}
