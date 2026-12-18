//! What basic ranges (RFC 4647 section 2.1) and extended ranges (section 2.2) take, and where each refuses a text.

use endonym::{
    range::{BasicRange, ExtendedRange, ParseErrorKind},
    tag::Rejected,
};

#[test]
fn the_wildcard_and_subtags_of_letters_then_letters_and_digits_are_basic_ranges() -> anyhow::Result<()> {
    for text in ["*", "de", "de-a", "de-1996"] {
        assert_eq!(BasicRange::parse(text)?.as_str(), text);
    }
    Ok(())
}

#[test]
fn a_malformed_basic_range_is_refused_with_its_defect() {
    for (text, offset, kind) in [
        ("", 0, ParseErrorKind::Empty),
        ("de-", 3, ParseErrorKind::EmptySubtag),
        ("1de", 0, ParseErrorKind::DigitInFirstSubtag),
        ("de-abcdefghi", 3, ParseErrorKind::SubtagTooLong),
        ("de_DE", 2, ParseErrorKind::InvalidCharacter('_')),
        ("de-*", 3, ParseErrorKind::MisplacedWildcard),
    ] {
        let refused = BasicRange::parse(text).err();
        assert_eq!(
            refused.map(|rejected| (rejected.error().offset(), rejected.error().kind())),
            Some((offset, kind)),
            "{text}"
        );
    }
}

#[test]
fn the_wildcard_is_an_extended_range_in_every_position() -> anyhow::Result<()> {
    for text in ["de-*-DE", "*-GB", "en-*", "*-*", "de-*-DE-1996"] {
        assert_eq!(ExtendedRange::parse(text)?.as_str(), text);
    }
    Ok(())
}

#[test]
fn a_malformed_extended_range_is_refused_with_its_defect() {
    for (text, offset, kind) in [
        ("e*", 1, ParseErrorKind::InvalidCharacter('*')),
        ("de1-*", 0, ParseErrorKind::DigitInFirstSubtag),
        ("toolongsub-*", 0, ParseErrorKind::SubtagTooLong),
        ("de-*-", 5, ParseErrorKind::EmptySubtag),
        ("de--*", 3, ParseErrorKind::EmptySubtag),
        ("de-*x", 3, ParseErrorKind::InvalidCharacter('*')),
    ] {
        let refused = ExtendedRange::parse(text).err();
        assert_eq!(
            refused.map(|rejected| (rejected.error().offset(), rejected.error().kind())),
            Some((offset, kind)),
            "{text}"
        );
    }
}

#[test]
fn a_refused_string_is_returned_to_the_caller() {
    let refused = BasicRange::parse(String::from("de_DE")).err();
    assert_eq!(refused.map(Rejected::into_input), Some(String::from("de_DE")));
}
