//! Basic language ranges (RFC 4647 section 2.1), which are the wildcard alone or subtags of letters and digits after one of letters.

use endonym_grammar::range::{ParseErrorKind, parse_basic_range};

/// The byte offset and kind of the error that refuses `text` as a basic range; `None` when it is one.
fn refused(text: &str) -> Option<(usize, ParseErrorKind)> {
    parse_basic_range(text).err().map(|error| (error.offset(), error.kind()))
}

#[test]
fn the_wildcard_and_the_ranges_of_rfc_4647_are_basic_ranges() -> anyhow::Result<()> {
    for text in ["*", "de", "de-a", "de-1996", "DE-ch", "x-whatever", "i-klingon", "abcdefgh-12345678"] {
        parse_basic_range(text)?;
    }
    Ok(())
}

#[test]
fn a_malformed_basic_range_is_refused_at_its_defect() {
    assert_eq!(refused(""), Some((0, ParseErrorKind::Empty)));
    assert_eq!(refused("de-"), Some((3, ParseErrorKind::EmptySubtag)));
    assert_eq!(refused("1de"), Some((0, ParseErrorKind::DigitInFirstSubtag)));
    assert_eq!(refused("de-abcdefghi"), Some((3, ParseErrorKind::SubtagTooLong)));
    assert_eq!(refused("de_DE"), Some((2, ParseErrorKind::InvalidCharacter('_'))));
}

#[test]
fn empty_subtags_overlong_subtags_and_other_characters_are_refused_where_they_are() {
    assert_eq!(refused("-de"), Some((0, ParseErrorKind::EmptySubtag)));
    assert_eq!(refused("de--DE"), Some((3, ParseErrorKind::EmptySubtag)));
    assert_eq!(refused("toolongsub"), Some((0, ParseErrorKind::SubtagTooLong)));
    assert_eq!(refused("d\u{e9}"), Some((1, ParseErrorKind::InvalidCharacter('\u{e9}'))));
    assert_eq!(refused("d*"), Some((1, ParseErrorKind::InvalidCharacter('*'))));
}

#[test]
fn a_wildcard_is_a_basic_range_only_alone() {
    assert_eq!(refused("*-de"), Some((0, ParseErrorKind::MisplacedWildcard)));
    assert_eq!(refused("de-*"), Some((3, ParseErrorKind::MisplacedWildcard)));
    assert_eq!(refused("de-*-DE"), Some((3, ParseErrorKind::MisplacedWildcard)));
}
