//! The `-t-` extension (RFC 6497) read through typed values.

use crate::subtag_texts::owned;
use endonym::{
    extension::{TransformedExtension, TransformedParseErrorKind},
    tag::{LanguageTag, ParseErrorKind},
};

/// A source language as its language, script, region and variants, each in the case RFC 5646 section 2.1.1 recommends.
type Source = (String, Option<String>, Option<String>, Vec<String>);

/// The `-t-` extension of `tag`, which must have one.
fn transformed_extension<'a>(tag: &'a LanguageTag<&str>) -> anyhow::Result<TransformedExtension<'a>> {
    tag.transformed_extension()?.ok_or_else(|| anyhow::anyhow!("{tag} has no -t- extension"))
}

/// The source language of `tag`; `None` when the extension has fields only.
fn source(tag: &LanguageTag<&str>) -> anyhow::Result<Option<Source>> {
    Ok(transformed_extension(tag)?.source().map(|source| {
        (
            source.language().to_string(),
            source.script().map(|script| script.to_string()),
            source.region().map(|region| region.to_string()),
            source.variants().map(|variant| variant.to_string()).collect(),
        )
    }))
}

/// The fields of `tag`, each separator with its subtags, in lowercase.
fn fields(tag: &LanguageTag<&str>) -> anyhow::Result<Vec<(String, Vec<String>)>> {
    Ok(transformed_extension(tag)?
        .fields()
        .map(|field| (field.separator().to_string(), field.subtags().map(|subtag| subtag.to_string()).collect()))
        .collect())
}

/// The offset and kind of the error the `-t-` extension of `text` breaks with.
fn refusal(text: &'static str) -> anyhow::Result<Option<(usize, TransformedParseErrorKind)>> {
    Ok(LanguageTag::parse(text)?
        .transformed_extension()
        .err()
        .map(|error| (error.offset(), error.kind())))
}

/// A source language of `language` alone, without script, region or variants.
fn language_only(language: &str) -> Source {
    (language.to_owned(), None, None, Vec::new())
}

/// "ja-t-it" is Japanese transformed from Italian, and "ja-Kana-t-it" Japanese Katakana transformed from Italian (RFC 6497 section 2.1).
#[test]
fn a_lone_source_language_is_read_without_fields() -> anyhow::Result<()> {
    for text in ["ja-t-it", "ja-Kana-t-it"] {
        let tag = LanguageTag::parse(text)?;
        assert_eq!(source(&tag)?, Some(language_only("it")), "{text}");
        assert_eq!(fields(&tag)?, [], "{text}");
        assert_eq!(transformed_extension(&tag)?.source().map(|source| source.as_str()), Some("it"), "{text}");
    }
    Ok(())
}

/// "und-Latn-t-und-cyrl" is in the Latin script, transformed from the Cyrillic script (RFC 6497 section 2.1).
#[test]
fn a_source_script_is_read_in_titlecase() -> anyhow::Result<()> {
    let tag = LanguageTag::parse("und-Latn-t-und-cyrl")?;
    assert_eq!(source(&tag)?, Some(("und".to_owned(), Some("Cyrl".to_owned()), None, Vec::new())));
    Ok(())
}

/// "und-Cyrl-t-und-latn-m0-ungegn" is transformed from Latin by the UNGEGN mechanism, which a date subtag may version (RFC 6497 sections 2.1 and 2.5).
#[test]
fn a_mechanism_field_follows_the_source_and_keeps_its_version_date() -> anyhow::Result<()> {
    let tag = LanguageTag::parse("und-Cyrl-t-und-latn-m0-ungegn")?;
    assert_eq!(source(&tag)?, Some(("und".to_owned(), Some("Latn".to_owned()), None, Vec::new())));
    assert_eq!(fields(&tag)?, [("m0".to_owned(), owned(&["ungegn"]))]);
    for (text, date) in [
        ("und-Cyrl-t-und-latn-m0-ungegn-2007", "2007"),
        ("und-Hebr-t-und-latn-m0-ungegn-1972", "1972"),
        ("und-Hebr-t-und-latn-m0-ungegn-1977", "1977"),
    ] {
        assert_eq!(fields(&LanguageTag::parse(text)?)?, [("m0".to_owned(), owned(&["ungegn", date]))], "{text}");
    }
    Ok(())
}

/// A mechanism versioned as "v21a" and by date, as in "ja-t-it-m0-xxx-v21a-2007" (RFC 6497 section 2.5).
#[test]
fn a_field_keeps_its_subtags_in_written_order() -> anyhow::Result<()> {
    let tag = LanguageTag::parse("ja-t-it-m0-xxx-v21a-2007")?;
    assert_eq!(fields(&tag)?, [("m0".to_owned(), owned(&["xxx", "v21a", "2007"]))]);
    let tag = LanguageTag::parse("ja-t-it-m0-xxx-v21b-2009")?;
    assert_eq!(fields(&tag)?, [("m0".to_owned(), owned(&["xxx", "v21b", "2009"]))]);
    Ok(())
}

/// The source of a hybrid may carry a region or a script (Unicode Technical Standard #35, Hybrid Locale Identifiers).
#[test]
fn the_hybrid_examples_read_their_source_and_field() -> anyhow::Result<()> {
    let tag = LanguageTag::parse("hi-Latn-t-en-h0-hybrid")?;
    assert_eq!(source(&tag)?, Some(language_only("en")));
    assert_eq!(fields(&tag)?, [("h0".to_owned(), owned(&["hybrid"]))]);
    let tag = LanguageTag::parse("ru-t-en-gb-h0-hybrid")?;
    assert_eq!(source(&tag)?, Some(("en".to_owned(), None, Some("GB".to_owned()), Vec::new())));
    let tag = LanguageTag::parse("en-t-zh-hant-h0-hybrid")?;
    assert_eq!(source(&tag)?, Some(("zh".to_owned(), Some("Hant".to_owned()), None, Vec::new())));
    Ok(())
}

/// RFC 6497 section 2.2 lets the source be omitted; Unicode Technical Standard #35 names keyboards such as "ja-t-k0-chromeos".
#[test]
fn fields_may_stand_without_a_source() -> anyhow::Result<()> {
    let tag = LanguageTag::parse("ja-t-k0-chromeos")?;
    assert_eq!(source(&tag)?, None);
    assert_eq!(fields(&tag)?, [("k0".to_owned(), owned(&["chromeos"]))]);
    assert_eq!(fields(&LanguageTag::parse("af-t-k0-android")?)?, [("k0".to_owned(), owned(&["android"]))]);
    Ok(())
}

#[test]
fn the_source_reads_its_variants() -> anyhow::Result<()> {
    let tag = LanguageTag::parse("en-t-de-CH-1996-fonipa-m0-ipa")?;
    assert_eq!(source(&tag)?, Some(("de".to_owned(), None, Some("CH".to_owned()), owned(&["1996", "fonipa"]))));
    Ok(())
}

/// A field holds at least one subtag after its separator (RFC 6497 section 2.2).
#[test]
fn a_field_separator_without_subtags_breaks_the_extension_at_the_separator() -> anyhow::Result<()> {
    assert_eq!(refusal("ja-t-m0")?, Some((5, TransformedParseErrorKind::EmptyField)));
    assert_eq!(refusal("ja-t-it-m0-k0-chromeos")?, Some((8, TransformedParseErrorKind::EmptyField)));
    Ok(())
}

/// Two identical field separators must not be present (RFC 6497 section 2.2).
#[test]
fn a_repeated_field_separator_breaks_the_extension_at_the_repeat() -> anyhow::Result<()> {
    assert_eq!(
        refusal("ja-t-it-m0-ungegn-M0-bgn")?,
        Some((18, TransformedParseErrorKind::DuplicateFieldSeparator))
    );
    Ok(())
}

/// The source is a canonical tag, which holds no extended language subtag, and the irregular grandfathered tags are not used (RFC 6497 section 2.2).
#[test]
fn a_source_with_an_extended_language_or_an_irregular_tag_is_refused() -> anyhow::Result<()> {
    assert_eq!(refusal("ja-t-zh-yue")?, Some((8, TransformedParseErrorKind::MisplacedSubtag)));
    assert_eq!(refusal("ja-t-en-gb-oed")?, Some((11, TransformedParseErrorKind::MisplacedSubtag)));
    assert_eq!(refusal("ja-t-sgn-be-fr")?, Some((12, TransformedParseErrorKind::InvalidFieldSeparator)));
    Ok(())
}

#[test]
fn a_two_character_subtag_where_a_separator_stands_must_be_one() -> anyhow::Result<()> {
    assert_eq!(refusal("ja-t-it-m0-ungegn-ab")?, Some((18, TransformedParseErrorKind::InvalidFieldSeparator)));
    assert_eq!(refusal("ja-t-1a")?, Some((5, TransformedParseErrorKind::InvalidFieldSeparator)));
    Ok(())
}

/// In "ja-t-i-ami" the `t` extension is empty and `i` starts another, which RFC 5646 does not take (RFC 6497 section 2.1).
#[test]
fn a_singleton_ends_the_t_extension() {
    let error = LanguageTag::parse("ja-t-i-ami").err();
    assert_eq!(
        error.map(|rejected| (rejected.error().offset(), rejected.error().kind())),
        Some((3, ParseErrorKind::EmptyExtension))
    );
}

/// RFC 6497 section 2.2 reads the source with the `language` production of RFC 5646, which takes four letters; validity is not checked, so a repeated variant is read as written.
#[test]
fn what_needs_the_registry_is_not_checked() -> anyhow::Result<()> {
    assert_eq!(source(&LanguageTag::parse("ja-t-abcd")?)?, Some(language_only("abcd")));
    let tag = LanguageTag::parse("ja-t-de-1996-1996")?;
    assert_eq!(source(&tag)?, Some(("de".to_owned(), None, None, owned(&["1996", "1996"]))));
    Ok(())
}

/// Subtags of the extension are not case sensitive (RFC 6497 section 2.3).
#[test]
fn separators_and_field_subtags_are_read_in_lowercase_whatever_their_case() -> anyhow::Result<()> {
    let tag = LanguageTag::parse("JA-T-IT-M0-UNGEGN")?;
    assert_eq!(fields(&tag)?, [("m0".to_owned(), owned(&["ungegn"]))]);
    assert_eq!(transformed_extension(&tag)?.as_str(), "T-IT-M0-UNGEGN");
    assert_eq!(transformed_extension(&tag)?.source().map(|source| source.as_str()), Some("IT"));
    Ok(())
}

#[test]
fn a_tag_without_a_t_extension_has_none() -> anyhow::Result<()> {
    for text in ["en-US", "en-u-ca-gregory", "en-x-t-it", "i-klingon"] {
        assert!(LanguageTag::parse(text)?.transformed_extension()?.is_none(), "{text}");
    }
    Ok(())
}

/// A mechanism versioned without a date, and a romanisation dated by a year (RFC 6497 section 2.5).
#[test]
fn the_versioned_examples_of_section_2_5_read_their_fields() -> anyhow::Result<()> {
    let tag = LanguageTag::parse("ja-t-it-m0-xxx-v21a")?;
    assert_eq!(fields(&tag)?, [("m0".to_owned(), owned(&["xxx", "v21a"]))]);
    let tag = LanguageTag::parse("und-Hebr-t-und-latn-m0-ungegn-2007")?;
    assert_eq!(fields(&tag)?, [("m0".to_owned(), owned(&["ungegn", "2007"]))]);
    Ok(())
}

#[test]
fn a_field_shows_its_text_as_written_and_is_found_by_its_separator() -> anyhow::Result<()> {
    let tag = LanguageTag::<&str>::try_from("ja-t-it-M0-xxx-v21a-2007-h0-hybrid")?;
    let transformed = transformed_extension(&tag)?;
    let field = transformed.field("m0".parse()?).ok_or_else(|| anyhow::anyhow!("{tag} has an m0 field"))?;
    assert_eq!(format!("{field} {field:?}"), "M0-xxx-v21a-2007 Field(\"M0-xxx-v21a-2007\")");
    assert_eq!(format!("{:?}", transformed.fields()), "[Field(\"M0-xxx-v21a-2007\"), Field(\"h0-hybrid\")]");
    assert!(transformed.field("s0".parse()?).is_none());
    Ok(())
}
