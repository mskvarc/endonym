//! The IANA Language Subtag Registry of File-Date 2026-11-30, the data file the tables are generated from, read through the record-jar grammar.

use endonym::registry::FieldName;
use endonym_grammar::record_jar::{FieldSpan, RecordSpan, parse_record_jar};
use endonym_registry_generator::REGISTRY;
use std::collections::BTreeMap;

/// Every record of the registry file in file order, the `File-Date` record first.
fn records() -> anyhow::Result<Vec<RecordSpan<'static>>> {
    Ok(parse_record_jar(REGISTRY)?.collect())
}

/// The fields of `record` named `name`, in registry order.
fn fields_named<'a>(record: &RecordSpan<'a>, name: FieldName) -> Vec<FieldSpan<'a>> {
    record.fields().filter(|field| field.name() == name.as_str()).collect()
}

/// The record whose `Subtag` field is `subtag`.
fn subtag_record(records: &[RecordSpan<'static>], subtag: &str) -> Option<RecordSpan<'static>> {
    records
        .iter()
        .copied()
        .find(|record| fields_named(record, FieldName::Subtag).iter().any(|field| field.body().as_str() == subtag))
}

#[test]
fn the_registry_is_the_file_date_record_and_9301_records() -> anyhow::Result<()> {
    let records = records()?;
    assert_eq!(records.len(), 9302);
    let file_date = records
        .first()
        .map(|record| record.fields().map(|field| (field.name(), field.body().as_str())).collect::<Vec<_>>());
    assert_eq!(file_date, Some(Vec::from([("File-Date", "2026-11-30")])));
    Ok(())
}

#[test]
fn records_of_each_type_count_as_rfc_5646_section_3_1_3_names_them() -> anyhow::Result<()> {
    let mut counts = BTreeMap::new();
    for record in records()? {
        for field in fields_named(&record, FieldName::Type) {
            *counts.entry(field.body().as_str()).or_insert(0) += 1;
        }
    }
    assert_eq!(
        counts,
        BTreeMap::from([
            ("extlang", 259),
            ("grandfathered", 26),
            ("language", 8278),
            ("redundant", 67),
            ("region", 305),
            ("script", 225),
            ("variant", 141),
        ])
    );
    Ok(())
}

#[test]
fn eighty_four_lines_are_folded() -> anyhow::Result<()> {
    let folds: usize = records()?
        .iter()
        .flat_map(RecordSpan::fields)
        .map(|field| field.body().as_str().matches('\n').count())
        .sum();
    assert_eq!(folds, 84);
    Ok(())
}

/// RFC 5646 section 3.1.1 folds a long body onto lines that start with a space.
#[test]
fn the_folded_ia_description_and_the_nb_description_read_as_written() -> anyhow::Result<()> {
    let records = records()?;
    let descriptions = |subtag: &str| -> anyhow::Result<Vec<String>> {
        let record = subtag_record(&records, subtag).ok_or_else(|| anyhow::anyhow!("{subtag} has a record"))?;
        Ok(fields_named(&record, FieldName::Description)
            .iter()
            .map(|field| field.body().to_string())
            .collect())
    };
    assert_eq!(
        descriptions("ia")?,
        ["Interlingua (IALA)", "Interlingua (International Auxiliary Language Association)"]
    );
    assert_eq!(descriptions("nb")?, ["Norwegian Bokmål"]);
    Ok(())
}

#[test]
fn every_date_is_a_full_date() -> anyhow::Result<()> {
    let mut dates = 0;
    for field in records()?.iter().flat_map(RecordSpan::fields) {
        if [FieldName::FileDate, FieldName::Added, FieldName::Deprecated]
            .iter()
            .any(|name| name.as_str() == field.name())
        {
            field.body().full_date()?;
            dates += 1;
        }
    }
    assert_eq!(dates, 1 + 9301 + 303);
    Ok(())
}

/// `..` in a field body denotes a range of values (RFC 5646 section 3.1.1).
#[test]
fn the_four_ranges_of_subtags_are_read_as_their_ends() -> anyhow::Result<()> {
    let ranges: Vec<(&str, &str)> = records()?
        .iter()
        .flat_map(|record| fields_named(record, FieldName::Subtag))
        .filter_map(|field| field.body().value_range())
        .collect();
    assert_eq!(ranges, [("qaa", "qtz"), ("Qaaa", "Qabx"), ("QM", "QZ"), ("XA", "XZ")]);
    Ok(())
}
