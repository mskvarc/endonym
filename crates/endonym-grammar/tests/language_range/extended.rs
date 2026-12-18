//! Extended language ranges (RFC 4647 section 2.2), which allow the wildcard in any position among subtags of letters and digits.

use endonym_grammar::range::{ParseErrorKind, parse_extended_range};

/// The byte offset and kind of the error that refuses `text` as an extended range; `None` when it is one.
fn refused(text: &str) -> Option<(usize, ParseErrorKind)> {
    parse_extended_range(text).err().map(|error| (error.offset(), error.kind()))
}

#[test]
fn the_wildcard_is_taken_in_every_position() -> anyhow::Result<()> {
    for text in ["de-*-DE", "*-GB", "en-*", "*-*", "de-*-DE-1996", "*", "de-DE"] {
        parse_extended_range(text)?;
    }
    Ok(())
}

#[test]
fn a_malformed_extended_range_is_refused_at_its_defect() {
    assert_eq!(refused("e*"), Some((1, ParseErrorKind::InvalidCharacter('*'))));
    assert_eq!(refused("de1-*"), Some((0, ParseErrorKind::DigitInFirstSubtag)));
    assert_eq!(refused("toolongsub-*"), Some((0, ParseErrorKind::SubtagTooLong)));
    assert_eq!(refused("de-*-"), Some((5, ParseErrorKind::EmptySubtag)));
    assert_eq!(refused("de--*"), Some((3, ParseErrorKind::EmptySubtag)));
    assert_eq!(refused("de-*x"), Some((3, ParseErrorKind::InvalidCharacter('*'))));
    assert_eq!(refused(""), Some((0, ParseErrorKind::Empty)));
}
