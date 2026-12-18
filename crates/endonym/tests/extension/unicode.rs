//! The `-u-` extension (RFC 6067, with the grammar of Unicode Technical Standard #35 section 3.2) read through typed values.

use crate::subtag_texts::owned;
use endonym::{
    extension::{Key, UnicodeExtension, UnicodeParseErrorKind},
    subtag::Singleton,
    tag::{LanguageTag, StructureError},
};

/// The attributes of `unicode` in lowercase.
fn attributes(unicode: &UnicodeExtension<'_>) -> Vec<String> {
    unicode.attributes().map(|attribute| attribute.to_string()).collect()
}

/// The keywords of `unicode`, each key with its type subtags, in lowercase.
fn keywords(unicode: &UnicodeExtension<'_>) -> Vec<(String, Vec<String>)> {
    unicode
        .keywords()
        .map(|keyword| (keyword.key().to_string(), keyword.types().map(|subtag| subtag.to_string()).collect()))
        .collect()
}

/// The `-u-` extension of `tag`, which must have one.
fn unicode_extension<'a>(tag: &'a LanguageTag<&str>) -> anyhow::Result<UnicodeExtension<'a>> {
    tag.unicode_extension()?.ok_or_else(|| anyhow::anyhow!("{tag} has no -u- extension"))
}

/// The type subtags of the first keyword of `key` in `tag`, in lowercase; `None` when no keyword has that key.
fn types_of(tag: &LanguageTag<&str>, key: &str) -> anyhow::Result<Option<Vec<String>>> {
    let unicode = unicode_extension(tag)?;
    Ok(unicode
        .keyword(key.parse()?)
        .map(|keyword| keyword.types().map(|subtag| subtag.to_string()).collect()))
}

/// "de-DE-u-attr-co-phonebk" has the attribute "attr" and the keyword "co-phonebk" (RFC 6067 section 2.1).
#[test]
fn the_rfc_6067_example_has_an_attribute_and_a_collation_keyword() -> anyhow::Result<()> {
    let tag = LanguageTag::parse("de-DE-u-attr-co-phonebk")?;
    let unicode = unicode_extension(&tag)?;
    assert_eq!(attributes(&unicode), ["attr"]);
    assert_eq!(keywords(&unicode), [("co".to_owned(), owned(&["phonebk"]))]);
    assert_eq!(unicode.as_str(), "u-attr-co-phonebk");
    Ok(())
}

/// Only the first keyword of a key conveys meaning, and a later one is ignored (RFC 6067 section 2.1).
#[test]
fn a_repeated_key_keeps_its_first_keyword() -> anyhow::Result<()> {
    let tag = LanguageTag::parse("en-u-ca-gregory-ca-buddhist")?;
    assert_eq!(types_of(&tag, "ca")?, Some(owned(&["gregory"])));
    assert_eq!(
        keywords(&unicode_extension(&tag)?),
        [("ca".to_owned(), owned(&["gregory"])), ("ca".to_owned(), owned(&["buddhist"]))]
    );
    let tag = LanguageTag::parse("en-u-ca-buddhist-ca-islamic")?;
    assert_eq!(types_of(&tag, "ca")?, Some(owned(&["buddhist"])));
    Ok(())
}

/// In "en-US-u-islamcal" the attribute "islamcal" stands without a keyword (RFC 5646 Appendix A).
#[test]
fn an_attribute_may_stand_alone() -> anyhow::Result<()> {
    let tag = LanguageTag::parse("en-US-u-islamcal")?;
    let unicode = unicode_extension(&tag)?;
    assert_eq!(attributes(&unicode), ["islamcal"]);
    assert_eq!(unicode.keywords().count(), 0);
    Ok(())
}

/// "en-u-foo-bar-nu-thai-ca-buddhist-kk-true" has the attributes "foo" and "bar" and three keywords (Unicode Technical Standard #35 section 3.2.1).
#[test]
fn the_uts_35_canonicalization_example_reads_in_written_order() -> anyhow::Result<()> {
    let tag = LanguageTag::parse("en-u-foo-bar-nu-thai-ca-buddhist-kk-true")?;
    let unicode = unicode_extension(&tag)?;
    assert_eq!(attributes(&unicode), ["foo", "bar"]);
    assert_eq!(
        keywords(&unicode),
        [
            ("nu".to_owned(), owned(&["thai"])),
            ("ca".to_owned(), owned(&["buddhist"])),
            ("kk".to_owned(), owned(&["true"]))
        ]
    );
    Ok(())
}

/// "und-u-ka" is a key without a type, and a calendar type may take two subtags, as in "ar-u-ca-islamic-civil" (Unicode Technical Standard #35, Key And Type Definitions).
#[test]
fn a_key_may_have_no_type_subtags_or_several() -> anyhow::Result<()> {
    assert_eq!(types_of(&LanguageTag::parse("und-u-ka")?, "ka")?, Some(Vec::new()));
    assert_eq!(
        types_of(&LanguageTag::parse("ar-u-ca-islamic-civil")?, "ca")?,
        Some(owned(&["islamic", "civil"]))
    );
    let tag = LanguageTag::parse("en-US-u-kn-va-posix")?;
    assert_eq!(
        keywords(&unicode_extension(&tag)?),
        [("kn".to_owned(), Vec::new()), ("va".to_owned(), owned(&["posix"]))]
    );
    Ok(())
}

/// "ja-u-xxx-yyy-ca-japanese" has two attributes before its keyword (Unicode Technical Standard #35, Old Locale Extension Syntax).
#[test]
fn several_attributes_come_before_the_keywords() -> anyhow::Result<()> {
    let tag = LanguageTag::parse("ja-u-xxx-yyy-ca-japanese")?;
    let unicode = unicode_extension(&tag)?;
    assert_eq!(attributes(&unicode), ["xxx", "yyy"]);
    assert_eq!(keywords(&unicode), [("ca".to_owned(), owned(&["japanese"]))]);
    Ok(())
}

/// Subtags of the extension are not case sensitive, and lowercase is canonical (RFC 6067 section 2.1.1).
#[test]
fn keys_and_types_are_read_in_lowercase_whatever_their_case() -> anyhow::Result<()> {
    let tag = LanguageTag::parse("DE-de-U-CO-PHONEBK")?;
    assert_eq!(types_of(&tag, "Co")?, Some(owned(&["phonebk"])));
    assert_eq!(unicode_extension(&tag)?.as_str(), "U-CO-PHONEBK");
    let key: Key = "CO".parse()?;
    assert_eq!(key, "co");
    Ok(())
}

/// A key is `alphanum alpha` (Unicode Technical Standard #35 section 3.2), so "c1" breaks the extension although RFC 5646 takes it.
#[test]
fn a_key_ending_with_a_digit_breaks_the_extension_at_the_key() -> anyhow::Result<()> {
    let error = LanguageTag::parse("en-u-c1-abc")?.unicode_extension().err();
    assert_eq!(error.map(|error| (error.offset(), error.kind())), Some((5, UnicodeParseErrorKind::InvalidKey)));
    let error = LanguageTag::parse("en-a-bbb-u-ca-gregory-c1")?.unicode_extension().err();
    assert_eq!(error.map(|error| (error.offset(), error.kind())), Some((22, UnicodeParseErrorKind::InvalidKey)));
    Ok(())
}

#[test]
fn a_tag_without_a_u_extension_has_none() -> anyhow::Result<()> {
    for text in ["en-US", "en-a-bbb", "en-x-u-ca", "x-u-ca", "i-klingon"] {
        assert!(LanguageTag::parse(text)?.unicode_extension()?.is_none(), "{text}");
    }
    Ok(())
}

/// "en-u-ca-buddhist-u-cf-standard" repeats the singleton, which RFC 5646 section 2.2.6 does not allow, and the first extension is read (Unicode Technical Standard #35 section 3.2).
#[test]
fn of_two_u_extensions_the_first_is_read() -> anyhow::Result<()> {
    let tag = LanguageTag::parse("en-u-ca-buddhist-u-cf-standard")?;
    assert_eq!(keywords(&unicode_extension(&tag)?), [("ca".to_owned(), owned(&["buddhist"]))]);
    assert_eq!(
        tag.check_structure(),
        Err(StructureError::DuplicateSingleton {
            singleton: "u".parse::<Singleton>()?,
            offset: 17
        })
    );
    Ok(())
}

#[test]
fn a_broken_t_extension_leaves_the_u_extension_readable() -> anyhow::Result<()> {
    let tag = LanguageTag::parse("en-u-ca-gregory-t-m0")?;
    assert_eq!(types_of(&tag, "ca")?, Some(owned(&["gregory"])));
    assert!(tag.transformed_extension().is_err());
    Ok(())
}

#[test]
fn the_normal_view_reads_the_same_extension_as_the_tag() -> anyhow::Result<()> {
    let tag = LanguageTag::parse("th-TH-u-nu-thai")?;
    let from_view = tag.as_normal().map(|normal| normal.unicode_extension()).transpose()?.flatten();
    assert_eq!(from_view.map(|unicode| unicode.as_str()), Some("u-nu-thai"));
    Ok(())
}

#[test]
fn a_keyword_shows_its_text_as_written_and_the_keywords_list_theirs() -> anyhow::Result<()> {
    let tag = LanguageTag::<&str>::try_from("en-u-CA-gregory-nu-arab")?;
    let unicode = tag.unicode_extension()?.ok_or_else(|| anyhow::anyhow!("{tag} has a -u- extension"))?;
    let keyword = unicode.keywords().next().ok_or_else(|| anyhow::anyhow!("{tag} has a keyword"))?;
    assert_eq!(keyword.as_str(), "CA-gregory");
    assert_eq!(format!("{keyword} {keyword:?}"), "CA-gregory Keyword(\"CA-gregory\")");
    assert_eq!(format!("{:?}", unicode.keywords()), "[Keyword(\"CA-gregory\"), Keyword(\"nu-arab\")]");
    assert_eq!(format!("{:?}", tag.extensions()), "[Extension(\"u-CA-gregory-nu-arab\")]");
    Ok(())
}
