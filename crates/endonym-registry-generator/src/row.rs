//! The values of a table row, written as the Rust that `endonym`'s record types decode.

use crate::GenerateError;
use endonym::{
    registry::{Date, SubtagRange, TextFields},
    tag::LanguageTag,
};
use endonym_grammar::tag::{SubtagUniqueness, TagKind, parse_language_tag};
use std::fmt::Display;

/// `text` as a Rust string literal.
pub(crate) fn literal(text: &str) -> String {
    format!("{text:?}")
}

/// `value`, a subtag or other value shown as its text, as an `Option` of a string literal.
pub(crate) fn optional_text<T: Display>(value: Option<T>) -> String {
    optional(value, |value| literal(&value.to_string()))
}

/// `value` written by `write`, as an `Option`.
pub(crate) fn optional<T>(value: Option<T>, write: impl FnOnce(T) -> String) -> String {
    value.map_or_else(|| "None".to_owned(), |value| format!("Some({})", write(value)))
}

/// `date` as the year, month and day of a date row.
pub(crate) fn date(date: Date) -> String {
    format!("({}, {}, {})", date.year(), date.month(), date.day())
}

/// The subtags of a record, the first one and, for a range, the last.
pub(crate) fn subtags<T: Display + PartialEq + Copy>(range: SubtagRange<T>) -> String {
    let first = literal(&range.first().to_string());
    if range.first() == range.last() {
        format!("({first}, None)")
    } else {
        format!("({first}, Some({}))", literal(&range.last().to_string()))
    }
}

/// The `Added`, `Deprecated`, `Description` and `Comments` fields of a record, each text followed by a line feed.
pub(crate) fn registration(added: Date, deprecated: Option<Date>, descriptions: TextFields<'_>, comments: TextFields<'_>) -> String {
    format!(
        "({}, {}, {}, {})",
        date(added),
        optional(deprecated, date),
        texts(descriptions),
        texts(comments)
    )
}

/// `fields`, each followed by a line feed, as one string literal.
fn texts(fields: TextFields<'_>) -> String {
    literal(&fields.flat_map(|text| [text, "\n"]).collect::<String>())
}

/// `tag` as a tag row, which holds its text, its kind and the end offset of each of its components.
///
/// # Errors
///
/// A [`GenerateError`] when the tag does not parse again or repeats a variant or a singleton.
pub(crate) fn tag(tag: &LanguageTag) -> Result<String, GenerateError> {
    let layout = parse_language_tag(tag.as_str()).map_err(|source| GenerateError::Tag { tag: tag.clone(), source })?;
    if layout.uniqueness() == SubtagUniqueness::Duplicated {
        return Err(GenerateError::RepeatedSubtag(tag.clone()));
    }
    let kind = match layout.kind() {
        TagKind::Normal => "TagKind::Normal".to_owned(),
        TagKind::PrivateUse => "TagKind::PrivateUse".to_owned(),
        TagKind::Grandfathered(grandfathered) => format!("TagKind::Grandfathered(Grandfathered::{grandfathered:?})"),
    };
    let [language, extlangs, script, region, variants, extensions] = layout.ends();
    Ok(format!(
        "({}, {kind}, [{language}, {extlangs}, {script}, {region}, {variants}, {extensions}])",
        literal(tag.as_str())
    ))
}

#[cfg(test)]
mod tests {
    use crate::{
        GenerateError,
        row::{date, literal, optional_text, tag},
    };
    use endonym::{
        registry::{BundledRegistry, SubtagRegistry},
        subtag::Language,
        tag::LanguageTag,
    };

    #[test]
    fn values_are_written_as_the_rust_a_row_holds() -> anyhow::Result<()> {
        assert_eq!(literal("\"Academic\" (\"governmental\")\n"), r#""\"Academic\" (\"governmental\")\n""#);
        assert_eq!(literal("Bokmål"), "\"Bokmål\"");
        assert_eq!(date(BundledRegistry.file_date()), "(2026, 11, 30)");
        assert_eq!(optional_text(Some("he".parse::<Language>()?)), "Some(\"he\")");
        assert_eq!(optional_text(None::<Language>), "None");
        Ok(())
    }

    #[test]
    fn a_tag_is_written_with_its_kind_and_component_ends() -> anyhow::Result<()> {
        assert_eq!(tag(&"sl-rozaj".parse::<LanguageTag>()?)?, "(\"sl-rozaj\", TagKind::Normal, [2, 2, 2, 2, 8, 8])");
        assert_eq!(
            tag(&"i-klingon".parse::<LanguageTag>()?)?,
            "(\"i-klingon\", TagKind::Grandfathered(Grandfathered::IKlingon), [0, 0, 0, 0, 0, 0])"
        );
        let repeated: LanguageTag = "de-1996-1996".parse()?;
        assert!(matches!(tag(&repeated), Err(GenerateError::RepeatedSubtag(refused)) if refused == repeated));
        Ok(())
    }
}
