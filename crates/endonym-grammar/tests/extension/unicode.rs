//! Spans of the examples of the `-u-` extension grammar (RFC 6067 with Unicode Technical Standard #35 section 3.2), and rejections at their byte offset in the tag.

use crate::tag_extensions::extensions;
use endonym_grammar::extension::{UnicodeExtensionSpan, UnicodeParseError, UnicodeParseErrorKind, key, parse_unicode_extension};

/// The `-u-` extension of the tag `text`, which must have one.
fn span(text: &str) -> anyhow::Result<UnicodeExtensionSpan<'_>> {
    parse_unicode_extension(extensions(text)?)?.ok_or_else(|| anyhow::anyhow!("{text:?} has no -u- extension"))
}

/// The keywords of `span`, each key with its type subtags, as written.
fn keywords<'a>(span: &UnicodeExtensionSpan<'a>) -> Vec<(&'a str, &'a str)> {
    span.keywords().map(|keyword| (keyword.key(), keyword.types())).collect()
}

/// The offset and kind of the error the `-u-` extension of `text` breaks with.
fn refusal(text: &str) -> anyhow::Result<Option<(usize, UnicodeParseErrorKind)>> {
    Ok(parse_unicode_extension(extensions(text)?)
        .err()
        .map(|error: UnicodeParseError| (error.offset(), error.kind())))
}

/// "de-DE-u-attr-co-phonebk" has the attribute "attr" and the keyword "co-phonebk" (RFC 6067 section 2.1).
#[test]
fn the_rfc_6067_example_splits_into_its_attribute_and_keyword() -> anyhow::Result<()> {
    let span = span("de-DE-u-attr-co-phonebk")?;
    assert_eq!(span.as_str(), "u-attr-co-phonebk");
    assert_eq!(span.attributes(), "-attr");
    assert_eq!(keywords(&span), [("co", "-phonebk")]);
    Ok(())
}

/// A repeated key is well-formed, and only its first keyword carries meaning (RFC 6067 section 2.1).
#[test]
fn a_repeated_key_is_read_as_written() -> anyhow::Result<()> {
    assert_eq!(keywords(&span("en-u-ca-gregory-ca-buddhist")?), [("ca", "-gregory"), ("ca", "-buddhist")]);
    Ok(())
}

#[test]
fn an_attribute_may_stand_alone() -> anyhow::Result<()> {
    let span = span("en-US-u-islamcal")?;
    assert_eq!(span.attributes(), "-islamcal");
    assert_eq!(keywords(&span), []);
    Ok(())
}

/// The example "en-u-foo-bar-nu-thai-ca-buddhist-kk-true" of Unicode Technical Standard #35 section 3.2.1.
#[test]
fn the_uts_35_canonicalization_example_splits_in_written_order() -> anyhow::Result<()> {
    let span = span("en-u-foo-bar-nu-thai-ca-buddhist-kk-true")?;
    assert_eq!(span.attributes(), "-foo-bar");
    assert_eq!(keywords(&span), [("nu", "-thai"), ("ca", "-buddhist"), ("kk", "-true")]);
    Ok(())
}

/// "und-u-ka" is a key without a type, and "ar-u-ca-islamic-civil" has a type of two subtags (Unicode Technical Standard #35, Key And Type Definitions).
#[test]
fn a_key_takes_any_number_of_type_subtags() -> anyhow::Result<()> {
    assert_eq!(keywords(&span("und-u-ka")?), [("ka", "")]);
    assert_eq!(keywords(&span("ar-u-ca-islamic-civil")?), [("ca", "-islamic-civil")]);
    assert_eq!(keywords(&span("en-US-u-kn-va-posix")?), [("kn", ""), ("va", "-posix")]);
    assert_eq!(keywords(&span("en-u-vt-00A4")?), [("vt", "-00A4")]);
    Ok(())
}

/// A key is `ukey = alphanum alpha` (Unicode Technical Standard #35 section 3.2), narrower than RFC 6067 so that a key never looks like a `-t-` field separator.
#[test]
fn a_two_character_subtag_that_is_not_a_key_is_refused_where_it_starts() -> anyhow::Result<()> {
    assert_eq!(refusal("en-u-c1-abc")?, Some((5, UnicodeParseErrorKind::InvalidKey)));
    assert_eq!(refusal("en-u-attr-12")?, Some((10, UnicodeParseErrorKind::InvalidKey)));
    assert_eq!(refusal("en-u-ca-gregory-m0-abc")?, Some((16, UnicodeParseErrorKind::InvalidKey)));
    assert_eq!(refusal("en-a-bbb-u-ca-gregory-c1")?, Some((22, UnicodeParseErrorKind::InvalidKey)));
    Ok(())
}

#[test]
fn only_the_first_u_extension_is_read() -> anyhow::Result<()> {
    assert_eq!(keywords(&span("en-u-ca-buddhist-u-cf-standard")?), [("ca", "-buddhist")]);
    assert_eq!(refusal("en-u-ca-buddhist-u-c1")?, None);
    Ok(())
}

#[test]
fn a_tag_without_a_u_extension_has_none() -> anyhow::Result<()> {
    for text in ["en-US", "en-a-bbb-t-it", "en-x-u-ca"] {
        assert_eq!(parse_unicode_extension(extensions(text)?)?, None, "{text}");
    }
    Ok(())
}

#[test]
fn the_key_validator_takes_one_key_in_any_case() {
    assert_eq!(key("ca"), Ok(()));
    assert_eq!(key("KA"), Ok(()));
    assert_eq!(key("0a"), Ok(()));
    for (text, offset, kind) in [
        ("", 0, UnicodeParseErrorKind::Empty),
        ("c1", 0, UnicodeParseErrorKind::InvalidKey),
        ("cal", 0, UnicodeParseErrorKind::InvalidKey),
        ("ca-gregory", 3, UnicodeParseErrorKind::InvalidKey),
        ("ca-", 3, UnicodeParseErrorKind::EmptySubtag),
        ("c\u{e4}", 1, UnicodeParseErrorKind::InvalidCharacter('\u{e4}')),
        ("abcdefghi", 0, UnicodeParseErrorKind::SubtagTooLong),
    ] {
        assert_eq!(key(text).map_err(|error| (error.offset(), error.kind())), Err((offset, kind)), "{text}");
    }
}
