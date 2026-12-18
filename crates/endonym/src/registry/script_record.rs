//! The record of a script subtag.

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
    subtag::Script,
};

/// A record of type `script` (RFC 5646 sections 2.2.3 and 3.1.2), which holds a script subtag, or a range of them such as `Qaaa..Qabx`, and what the registry says of it.
///
/// ```
/// use endonym::registry::{BundledRegistry, SubtagRegistry};
///
/// let registry = BundledRegistry;
/// let latin = registry.script("Latn".parse()?);
/// assert!(latin.is_some_and(|record| record.deprecated().is_none()));
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ScriptRecord {
    /// The subtag from the `Subtag` field, or the range of subtags it spells, such as `Latn`, or the range `Qaaa..Qabx`.
    subtags: SubtagRange<Script>,
    /// `Added`, `Deprecated`, `Description` and `Comments`.
    registration: Registration,
    /// The subtag from the `Preferred-Value` field that replaces this one; `None` when the record has no such field.
    preferred_value: Option<Script>,
}

/// A script record of a table, with its subtags, its registration and its `Preferred-Value`.
#[cfg(feature = "bundled-registry")]
pub(crate) type ScriptRow = (SubtagsRow, RegistrationRow, Option<&'static str>);

impl ScriptRecord {
    /// The record a table row spells.
    #[cfg(feature = "bundled-registry")]
    pub(crate) const fn from_row(row: ScriptRow) -> ScriptRecord {
        let (subtags, registration, preferred_value) = row;
        ScriptRecord {
            subtags: row_subtags!(Script, subtags),
            registration: Registration::from_row(registration),
            preferred_value: row_value!(Script, optional preferred_value),
        }
    }

    /// The script record `reader` reads.
    ///
    /// # Errors
    ///
    /// A [`LoadError`] for a field the record lacks, holds twice or may not hold, or a value of the wrong kind.
    pub(crate) fn read(reader: &RecordReader<'_>) -> Result<ScriptRecord, LoadError> {
        reader.refuse(&FieldName::NOT_IN_SCRIPT_OR_REGION)?;
        Ok(ScriptRecord {
            subtags: reader.subtags()?,
            registration: Registration::read(reader)?,
            preferred_value: reader.value(FieldName::PreferredValue)?,
        })
    }

    /// The subtag the record registers, or its range of subtags.
    #[must_use]
    pub const fn subtags(&self) -> SubtagRange<Script> {
        self.subtags
    }

    /// The script subtag that replaces this one (RFC 5646 section 3.1.7); `None` when the record names none.
    #[must_use]
    pub const fn preferred_value(&self) -> Option<Script> {
        self.preferred_value
    }

    registration_accessors!();
}

#[cfg(all(test, feature = "bundled-registry"))]
mod tests {
    use crate::registry::{ScriptRecord, record_reader::tests::reader};

    #[test]
    fn a_record_read_from_its_text_equals_its_table_row() -> anyhow::Result<()> {
        let text = "Type: script\nSubtag: Qaai\nDescription: Inherited\nAdded: 2005-10-16\nDeprecated: 2007-07-28\nPreferred-Value: Zinh\n";
        let read = ScriptRecord::read(&reader(text)?)?;
        assert_eq!(
            read,
            ScriptRecord::from_row((("Qaai", None), ((2005, 10, 16), Some((2007, 7, 28)), "Inherited\n", ""), Some("Zinh")))
        );
        assert_eq!(read.preferred_value(), Some("Zinh".parse()?));
        Ok(())
    }
}
