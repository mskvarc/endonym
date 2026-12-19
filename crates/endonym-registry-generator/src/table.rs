//! The text of each table file of the bundled registry.

use crate::{
    GenerateError,
    GeneratedFile,
    row::{date, literal, optional, optional_text, registration, subtags, tag},
};
use endonym::registry::{Date, ExtlangRecord, LanguageRecord, RegionRecord, Scope, ScriptRecord, VariantRecord, WholeTagRecord};
use std::{collections::BTreeSet, fmt::Write};

/// The opening of a table file, which says what the file holds and where it comes from.
fn header(holds: &str, file_date: Date) -> String {
    format!(
        "//! {holds} of the bundled registry, generated from the IANA Language Subtag Registry of File-Date {file_date}. Regenerate the file instead of editing it.\n\n"
    )
}

/// Writes to `text` the static `constant` documented as `doc`, an array of `record_type` whose elements are each decoded from one of `rows`.
fn records_static(text: &mut String, doc: &str, constant: &str, record_type: &str, rows: &[String]) -> Result<(), GenerateError> {
    writeln!(text, "/// {doc}")?;
    writeln!(text, "pub(crate) static {constant}: [{record_type}; {}] = [", rows.len())?;
    for row in rows {
        writeln!(text, "    {record_type}::from_row({row}),")?;
    }
    writeln!(text, "];")?;
    Ok(())
}

/// The rows of `$records`, script or region records, which hold the subtags, the registration and the preferred value under the same accessors.
macro_rules! plain_rows {
    ($records:expr) => {
        $records
            .iter()
            .map(|record| {
                ::std::format!(
                    "({}, {}, {})",
                    $crate::row::subtags(record.subtags()),
                    $crate::row::registration(record.added(), record.deprecated(), record.descriptions(), record.comments()),
                    $crate::row::optional_text(record.preferred_value()),
                )
            })
            .collect::<::std::vec::Vec<::std::string::String>>()
    };
}

/// The import of the `Scope` variants `scopes` use, one by its path and several as a list.
fn scope_imports(scopes: impl Iterator<Item = Scope>) -> String {
    let names: BTreeSet<String> = scopes.map(|scope| format!("{scope:?}")).collect();
    let list = names.iter().map(String::as_str).collect::<Vec<_>>().join(", ");
    if names.len() == 1 {
        format!("Scope::{list}")
    } else {
        format!("Scope::{{{list}}}")
    }
}

/// The file `file_date.rs`, which holds the registry's `File-Date` as the constant `FILE_DATE`.
pub(crate) fn file_date(file_date: Date) -> Result<GeneratedFile, GenerateError> {
    let mut text = header("The date", file_date);
    writeln!(text, "use crate::registry::Date;\n")?;
    writeln!(text, "/// `File-Date` of the bundled registry.")?;
    writeln!(text, "pub(crate) const FILE_DATE: Date = Date::from_checked{};", date(file_date))?;
    Ok(GeneratedFile::new("file_date.rs", text))
}

/// The file `languages.rs`, which holds the static `LANGUAGES` with one row for each language record of `records`, in their order.
pub(crate) fn languages(file_date: Date, records: &[LanguageRecord]) -> Result<GeneratedFile, GenerateError> {
    let mut text = header("The language records", file_date);
    let scopes = scope_imports(records.iter().map(LanguageRecord::scope));
    writeln!(text, "use crate::registry::{{LanguageRecord, {scopes}}};\n")?;
    let rows: Vec<String> = records
        .iter()
        .map(|record| {
            format!(
                "({}, {}, {}, ({}, {}, {:?}))",
                subtags(record.subtags()),
                registration(record.added(), record.deprecated(), record.descriptions(), record.comments()),
                optional_text(record.preferred_value()),
                optional_text(record.suppress_script()),
                optional_text(record.macrolanguage()),
                record.scope(),
            )
        })
        .collect();
    records_static(
        &mut text,
        "The language records of the bundled registry, in lookup order.",
        "LANGUAGES",
        "LanguageRecord",
        &rows,
    )?;
    Ok(GeneratedFile::new("languages.rs", text))
}

/// The file `extlangs.rs`, which holds the static `EXTLANGS` with one row for each extended language record of `records`, in their order.
pub(crate) fn extlangs(file_date: Date, records: &[ExtlangRecord]) -> Result<GeneratedFile, GenerateError> {
    let mut text = header("The extended language records", file_date);
    let scopes = scope_imports(records.iter().map(ExtlangRecord::scope));
    writeln!(text, "use crate::{{registry::{{ExtlangRecord, {scopes}}}, tag::TagKind}};\n")?;
    let rows = records
        .iter()
        .map(|record| {
            Ok(format!(
                "({}, {}, {}, {}, ({}, {}, {:?}))",
                subtags(record.subtags()),
                registration(record.added(), record.deprecated(), record.descriptions(), record.comments()),
                literal(record.preferred_value().as_str()),
                tag(record.prefix())?,
                optional_text(record.suppress_script()),
                optional_text(record.macrolanguage()),
                record.scope(),
            ))
        })
        .collect::<Result<Vec<String>, GenerateError>>()?;
    records_static(
        &mut text,
        "The extended language records of the bundled registry, in lookup order.",
        "EXTLANGS",
        "ExtlangRecord",
        &rows,
    )?;
    Ok(GeneratedFile::new("extlangs.rs", text))
}

/// The file `scripts.rs`, which holds the static `SCRIPTS` with one row for each script record of `records`, in their order.
pub(crate) fn scripts(file_date: Date, records: &[ScriptRecord]) -> Result<GeneratedFile, GenerateError> {
    let mut text = header("The script records", file_date);
    writeln!(text, "use crate::registry::ScriptRecord;\n")?;
    records_static(
        &mut text,
        "The script records of the bundled registry, in lookup order.",
        "SCRIPTS",
        "ScriptRecord",
        &plain_rows!(records),
    )?;
    Ok(GeneratedFile::new("scripts.rs", text))
}

/// The file `regions.rs`, which holds the static `REGIONS` with one row for each region record of `records`, in their order.
pub(crate) fn regions(file_date: Date, records: &[RegionRecord]) -> Result<GeneratedFile, GenerateError> {
    let mut text = header("The region records", file_date);
    writeln!(text, "use crate::registry::RegionRecord;\n")?;
    records_static(
        &mut text,
        "The region records of the bundled registry, in lookup order.",
        "REGIONS",
        "RegionRecord",
        &plain_rows!(records),
    )?;
    Ok(GeneratedFile::new("regions.rs", text))
}

/// The file `variants.rs`, which holds the static `VARIANTS` with one row for each variant record of `records` in their order. Each list of prefixes is a `static` of its own that the record borrows.
pub(crate) fn variants(file_date: Date, records: &[VariantRecord]) -> Result<GeneratedFile, GenerateError> {
    let mut text = header("The variant records", file_date);
    writeln!(
        text,
        "use crate::{{registry::{{VariantRecord, table_row::tag}}, tag::{{LanguageTag, TagKind}}}};"
    )?;
    let mut rows = Vec::new();
    for record in records {
        let variant = record.subtags().first();
        let prefixes = if record.prefixes().is_empty() {
            "&[]".to_owned()
        } else {
            let name = format!("PREFIXES_{}", variant.as_str().to_ascii_uppercase());
            writeln!(text, "\n/// The prefixes of the variant `{variant}`.")?;
            writeln!(text, "static {name}: [LanguageTag; {}] = [", record.prefixes().len())?;
            for prefix in record.prefixes() {
                writeln!(text, "    tag({}),", tag(prefix)?)?;
            }
            writeln!(text, "];")?;
            format!("&{name}")
        };
        rows.push(format!(
            "({}, {}, {}, {prefixes})",
            subtags(record.subtags()),
            registration(record.added(), record.deprecated(), record.descriptions(), record.comments()),
            optional_text(record.preferred_value()),
        ));
    }
    writeln!(text)?;
    records_static(
        &mut text,
        "The variant records of the bundled registry, in lookup order.",
        "VARIANTS",
        "VariantRecord",
        &rows,
    )?;
    Ok(GeneratedFile::new("variants.rs", text))
}

/// The file `whole_tags.rs`, which holds the static `WHOLE_TAGS` with one row for each grandfathered or redundant record of `records`, in their order.
pub(crate) fn whole_tags(file_date: Date, records: &[WholeTagRecord]) -> Result<GeneratedFile, GenerateError> {
    let mut text = header("The grandfathered and redundant records", file_date);
    writeln!(text, "use crate::{{registry::WholeTagRecord, tag::{{Grandfathered, TagKind}}}};\n")?;
    let rows = records
        .iter()
        .map(|record| {
            let preferred_value = record.preferred_value().map(tag).transpose()?;
            Ok(format!(
                "({}, {}, {})",
                tag(record.tag())?,
                registration(record.added(), record.deprecated(), record.descriptions(), record.comments()),
                optional(preferred_value, |row| row),
            ))
        })
        .collect::<Result<Vec<String>, GenerateError>>()?;
    records_static(
        &mut text,
        "The grandfathered and redundant records of the bundled registry, in the order of their tags.",
        "WHOLE_TAGS",
        "WholeTagRecord",
        &rows,
    )?;
    Ok(GeneratedFile::new("whole_tags.rs", text))
}

#[cfg(test)]
mod tests {
    use crate::table::{file_date, scope_imports};
    use endonym::registry::{BundledRegistry, Scope, SubtagRegistry};

    #[test]
    fn the_file_date_is_a_constant_date() -> anyhow::Result<()> {
        let file = file_date(BundledRegistry.file_date())?;
        assert!(
            file.contents()
                .ends_with("pub(crate) const FILE_DATE: Date = Date::from_checked(2026, 11, 30);\n")
        );
        Ok(())
    }

    #[test]
    fn only_the_scopes_in_use_are_imported_each_once_in_order() {
        assert_eq!(
            scope_imports([Scope::Special, Scope::Individual, Scope::Special].into_iter()),
            "Scope::{Individual, Special}"
        );
        assert_eq!(scope_imports([Scope::Individual].into_iter()), "Scope::Individual");
    }
}
