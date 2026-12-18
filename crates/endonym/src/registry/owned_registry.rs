//! A registry loaded at runtime from the text IANA publishes.

use crate::registry::{
    ExtlangRecord,
    FieldName,
    LanguageRecord,
    LoadError,
    RegionRecord,
    ScriptRecord,
    SubtagRegistry,
    VariantRecord,
    WholeTagRecord,
    record_reader::RecordReader,
    record_type::RecordType,
    subtag_value::into_lookup_order,
    whole_tag_record,
};
use alloc::vec::Vec;
use endonym_grammar::record_jar::{RecordSpan, parse_record_jar};
use jiff::civil::Date;

/// An IANA Language Subtag Registry loaded at runtime from its text (RFC 5646 section 3.1), so a newer registry is read without a new release of this crate.
///
/// ```
/// use endonym::registry::{OwnedRegistry, SubtagRegistry};
///
/// let text = "File-Date: 2026-11-30\n%%\nType: language\nSubtag: de\nDescription: German\nAdded: 2005-10-16\nSuppress-Script: Latn\n";
/// let registry = OwnedRegistry::from_text(text)?;
/// assert_eq!(registry.file_date().to_string(), "2026-11-30");
/// let german = registry.language("de".parse()?);
/// assert_eq!(german.and_then(|record| record.suppress_script()), Some("Latn".parse()?));
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnedRegistry {
    /// The date of the registry's first record, its `File-Date` (RFC 5646 section 3.1.2), which tells a newer registry from an older one.
    file_date: Date,
    /// The language records, in lookup order.
    languages: Vec<LanguageRecord>,
    /// The extended language records, in lookup order.
    extlangs: Vec<ExtlangRecord>,
    /// The script records, in lookup order.
    scripts: Vec<ScriptRecord>,
    /// The region records, in lookup order.
    regions: Vec<RegionRecord>,
    /// The variant records, in lookup order.
    variants: Vec<VariantRecord>,
    /// The grandfathered and redundant records, in the order of their tags.
    whole_tags: Vec<WholeTagRecord>,
}

/// The records of a registry text as they are read, each with the byte offset of its subtag or tag, before they are put in lookup order.
#[derive(Debug, Default)]
struct ReadRecords {
    /// The records of `Type: language`, in text order.
    languages: Vec<(LanguageRecord, usize)>,
    /// The records of `Type: extlang`, in text order.
    extlangs: Vec<(ExtlangRecord, usize)>,
    /// The records of `Type: script`, in text order.
    scripts: Vec<(ScriptRecord, usize)>,
    /// The records of `Type: region`, in text order.
    regions: Vec<(RegionRecord, usize)>,
    /// The records of `Type: variant`, in text order.
    variants: Vec<(VariantRecord, usize)>,
    /// The records of `Type: grandfathered` and `Type: redundant`, in text order.
    whole_tags: Vec<(WholeTagRecord, usize)>,
}

impl OwnedRegistry {
    /// Loads a registry from `text`, the record-jar file of RFC 5646 section 3.1.1 that IANA publishes, which holds a `File-Date` record and then a record for each subtag, range of subtags or whole tag.
    ///
    /// Fields RFC 5646 does not define are ignored, as its section 3.1.2 asks. Descriptions and comments are kept only with the `registry-descriptions` feature.
    ///
    /// # Errors
    ///
    /// A [`LoadError`] naming a defect of `text` and its byte offset. The defect is the first break of the record-jar format, or, in a text without one, the first record that lacks, repeats or may not hold a field or holds a value of the wrong kind. A text with neither fails on a subtag or tag that two records register, at the later of the two. Duplicates are found once every record is read, one record type at a time.
    pub fn from_text(text: &str) -> Result<OwnedRegistry, LoadError> {
        let mut records = parse_record_jar(text)?;
        let file_date = records.next().map_or_else(|| Err(missing_file_date()), file_date)?;
        let mut read = ReadRecords::default();
        for record in records {
            read.add(&RecordReader::new(record)?)?;
        }
        Ok(OwnedRegistry {
            file_date,
            languages: into_lookup_order(read.languages, LanguageRecord::subtags)?,
            extlangs: into_lookup_order(read.extlangs, ExtlangRecord::subtags)?,
            scripts: into_lookup_order(read.scripts, ScriptRecord::subtags)?,
            regions: into_lookup_order(read.regions, RegionRecord::subtags)?,
            variants: into_lookup_order(read.variants, VariantRecord::subtags)?,
            whole_tags: whole_tag_record::into_lookup_order(read.whole_tags)?,
        })
    }
}

impl SubtagRegistry for OwnedRegistry {
    fn file_date(&self) -> Date {
        self.file_date
    }

    fn languages(&self) -> &[LanguageRecord] {
        &self.languages
    }

    fn extlangs(&self) -> &[ExtlangRecord] {
        &self.extlangs
    }

    fn scripts(&self) -> &[ScriptRecord] {
        &self.scripts
    }

    fn regions(&self) -> &[RegionRecord] {
        &self.regions
    }

    fn variants(&self) -> &[VariantRecord] {
        &self.variants
    }

    fn whole_tags(&self) -> &[WholeTagRecord] {
        &self.whole_tags
    }
}

impl ReadRecords {
    /// Reads the record `reader` reads by its type and keeps it.
    ///
    /// # Errors
    ///
    /// The [`LoadError`] of the record's first defect.
    fn add(&mut self, reader: &RecordReader<'_>) -> Result<(), LoadError> {
        reader.refuse(&[FieldName::FileDate])?;
        let record_type = reader.record_type()?;
        let offset = [FieldName::Subtag, FieldName::Tag]
            .into_iter()
            .find_map(|name| reader.field(name))
            .map_or(reader.offset(), |field| field.body().offset());
        match record_type {
            RecordType::Language => self.languages.push((LanguageRecord::read(reader)?, offset)),
            RecordType::Extlang => self.extlangs.push((ExtlangRecord::read(reader)?, offset)),
            RecordType::Script => self.scripts.push((ScriptRecord::read(reader)?, offset)),
            RecordType::Region => self.regions.push((RegionRecord::read(reader)?, offset)),
            RecordType::Variant => self.variants.push((VariantRecord::read(reader)?, offset)),
            RecordType::Grandfathered | RecordType::Redundant => self.whole_tags.push((WholeTagRecord::read(reader, record_type)?, offset)),
        }
        Ok(())
    }
}

/// The date of the `File-Date` record, the first of the registry, which holds that one field (RFC 5646 section 3.1.2).
///
/// # Errors
///
/// A [`LoadError`] when the record has no `File-Date` field or holds no date in it, or holds another field RFC 5646 defines, as the record after it would when the `%%` line between them is missing.
fn file_date(record: RecordSpan<'_>) -> Result<Date, LoadError> {
    let reader = RecordReader::new(record)?;
    let date = reader.required_date(FieldName::FileDate)?;
    // `File-Date` is the first of the fields in declaration order.
    let [_, others @ ..] = FieldName::ALL;
    reader.refuse(&others)?;
    Ok(date)
}

/// The error of a registry without a `File-Date` record, which a registry that parsed always has a record for.
const fn missing_file_date() -> LoadError {
    LoadError::MissingField {
        field: FieldName::FileDate,
        offset: 0,
    }
}
