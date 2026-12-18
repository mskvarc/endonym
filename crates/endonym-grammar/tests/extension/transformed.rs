//! Spans of the examples of the `-t-` extension grammar (RFC 6497 section 2.2), and rejections at their byte offset in the tag.

use crate::tag_extensions::extensions;
use endonym_grammar::extension::{TransformedExtensionSpan, TransformedParseError, TransformedParseErrorKind, field_separator, parse_transformed_extension};

/// The `-t-` extension of the tag `text`, which must have one.
fn span(text: &str) -> anyhow::Result<TransformedExtensionSpan<'_>> {
    parse_transformed_extension(extensions(text)?)?.ok_or_else(|| anyhow::anyhow!("{text:?} has no -t- extension"))
}

/// The source language of `span` as its language, script, region and variants, as written.
fn source<'a>(span: &TransformedExtensionSpan<'a>) -> Option<(&'a str, Option<&'a str>, Option<&'a str>, &'a str)> {
    span.source()
        .map(|source| (source.language(), source.script(), source.region(), source.variants()))
}

/// The fields of `span`, each separator with its subtags, as written.
fn fields<'a>(span: &TransformedExtensionSpan<'a>) -> Vec<(&'a str, &'a str)> {
    span.fields().map(|field| (field.separator(), field.subtags())).collect()
}

/// The offset and kind of the error the `-t-` extension of `text` breaks with.
fn refusal(text: &str) -> anyhow::Result<Option<(usize, TransformedParseErrorKind)>> {
    Ok(parse_transformed_extension(extensions(text)?)
        .err()
        .map(|error: TransformedParseError| (error.offset(), error.kind())))
}

/// "ja-t-it", "ja-Kana-t-it" and "und-Latn-t-und-cyrl", from RFC 6497 section 2.1.
#[test]
fn the_rfc_6497_examples_split_into_their_source_language() -> anyhow::Result<()> {
    let it = span("ja-t-it")?;
    assert_eq!(source(&it), Some(("it", None, None, "")));
    assert_eq!(it.source().map(|source| source.as_str()), Some("it"));
    assert_eq!(fields(&it), []);
    assert_eq!(source(&span("ja-Kana-t-it")?), Some(("it", None, None, "")));
    assert_eq!(source(&span("und-Latn-t-und-cyrl")?), Some(("und", Some("cyrl"), None, "")));
    Ok(())
}

/// "und-Cyrl-t-und-latn-m0-ungegn-2007" and the versioned mechanism of "ja-t-it-m0-xxx-v21a-2007", from RFC 6497 sections 2.1 and 2.5.
#[test]
fn a_mechanism_field_keeps_its_subtags_in_order() -> anyhow::Result<()> {
    let ungegn = span("und-Cyrl-t-und-latn-m0-ungegn-2007")?;
    assert_eq!(source(&ungegn), Some(("und", Some("latn"), None, "")));
    assert_eq!(fields(&ungegn), [("m0", "-ungegn-2007")]);
    assert_eq!(fields(&span("ja-t-it-m0-xxx-v21a-2007")?), [("m0", "-xxx-v21a-2007")]);
    Ok(())
}

/// "ru-t-en-gb-h0-hybrid", "en-t-zh-hant-h0-hybrid" and "ja-t-k0-chromeos", from the Hybrid Locale Identifiers and the keyboard names of Unicode Technical Standard #35.
#[test]
fn the_uts_35_examples_split_into_source_and_fields() -> anyhow::Result<()> {
    let hybrid = span("ru-t-en-gb-h0-hybrid")?;
    assert_eq!(source(&hybrid), Some(("en", None, Some("gb"), "")));
    assert_eq!(fields(&hybrid), [("h0", "-hybrid")]);
    assert_eq!(source(&span("en-t-zh-hant-h0-hybrid")?), Some(("zh", Some("hant"), None, "")));
    let keyboard = span("ja-t-k0-chromeos")?;
    assert_eq!(source(&keyboard), None);
    assert_eq!(fields(&keyboard), [("k0", "-chromeos")]);
    Ok(())
}

#[test]
fn the_source_takes_variants_after_its_region() -> anyhow::Result<()> {
    assert_eq!(source(&span("en-t-de-CH-1996-fonipa-m0-ipa")?), Some(("de", None, Some("CH"), "-1996-fonipa")));
    Ok(())
}

/// A field is `fsep 1*("-" 3*8alphanum)`, and two identical field separators must not be present (RFC 6497 section 2.2).
#[test]
fn a_field_needs_subtags_and_a_separator_of_its_own() -> anyhow::Result<()> {
    assert_eq!(refusal("ja-t-m0")?, Some((5, TransformedParseErrorKind::EmptyField)));
    assert_eq!(refusal("ja-t-it-m0-k0-chromeos")?, Some((8, TransformedParseErrorKind::EmptyField)));
    assert_eq!(
        refusal("ja-t-it-m0-ungegn-M0-bgn")?,
        Some((18, TransformedParseErrorKind::DuplicateFieldSeparator))
    );
    Ok(())
}

/// The source is a canonical tag, which holds no extended language subtag, and its subtags come in the order of RFC 5646 (RFC 6497 section 2.2).
#[test]
fn a_subtag_out_of_place_in_the_source_is_refused() -> anyhow::Result<()> {
    assert_eq!(refusal("ja-t-zh-yue")?, Some((8, TransformedParseErrorKind::MisplacedSubtag)));
    assert_eq!(refusal("ja-t-en-gb-oed")?, Some((11, TransformedParseErrorKind::MisplacedSubtag)));
    assert_eq!(refusal("ja-t-123")?, Some((5, TransformedParseErrorKind::MisplacedSubtag)));
    assert_eq!(refusal("ja-t-de-latn-latn")?, Some((13, TransformedParseErrorKind::MisplacedSubtag)));
    Ok(())
}

#[test]
fn a_short_subtag_where_a_separator_stands_must_be_one() -> anyhow::Result<()> {
    assert_eq!(refusal("ja-t-1a")?, Some((5, TransformedParseErrorKind::InvalidFieldSeparator)));
    assert_eq!(refusal("ja-t-it-DE-FR")?, Some((11, TransformedParseErrorKind::InvalidFieldSeparator)));
    assert_eq!(refusal("ja-t-it-m0-ungegn-ab")?, Some((18, TransformedParseErrorKind::InvalidFieldSeparator)));
    Ok(())
}

#[test]
fn only_the_first_t_extension_is_read() -> anyhow::Result<()> {
    assert_eq!(source(&span("en-t-it-t-m0")?), Some(("it", None, None, "")));
    Ok(())
}

#[test]
fn a_tag_without_a_t_extension_has_none() -> anyhow::Result<()> {
    for text in ["en-US", "en-u-ca-gregory", "en-x-t-it"] {
        assert_eq!(parse_transformed_extension(extensions(text)?)?, None, "{text}");
    }
    Ok(())
}

#[test]
fn the_field_separator_validator_takes_one_separator_in_any_case() {
    assert_eq!(field_separator("m0"), Ok(()));
    assert_eq!(field_separator("H0"), Ok(()));
    for (text, offset, kind) in [
        ("", 0, TransformedParseErrorKind::Empty),
        ("0m", 0, TransformedParseErrorKind::InvalidFieldSeparator),
        ("mm", 0, TransformedParseErrorKind::InvalidFieldSeparator),
        ("m0-abc", 3, TransformedParseErrorKind::InvalidFieldSeparator),
        ("-m0", 0, TransformedParseErrorKind::EmptySubtag),
        ("m_", 1, TransformedParseErrorKind::InvalidCharacter('_')),
    ] {
        assert_eq!(
            field_separator(text).map_err(|error| (error.offset(), error.kind())),
            Err((offset, kind)),
            "{text}"
        );
    }
}
