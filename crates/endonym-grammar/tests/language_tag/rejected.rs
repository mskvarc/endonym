//! Text that is not a well-formed tag, and the defect and byte offset each is rejected with.

use endonym_grammar::tag::{Expected, ExpectedSet, MAX_LENGTH, ParseErrorKind, parse_language_tag};

/// The byte offset and kind of the error that refuses `text`, which must not be a well-formed tag.
fn rejection(text: &str) -> (usize, ParseErrorKind) {
    let error = parse_language_tag(text).unwrap_err();
    (error.offset(), error.kind())
}

/// The kind of error of a subtag where only the items of `expected` may stand.
fn misplaced(expected: impl IntoIterator<Item = Expected>) -> ParseErrorKind {
    ParseErrorKind::Misplaced {
        expected: expected.into_iter().collect::<ExpectedSet>(),
    }
}

#[test]
fn an_empty_text_is_refused_as_empty_at_its_start() {
    assert_eq!(rejection(""), (0, ParseErrorKind::Empty));
}

#[test]
fn a_leading_trailing_or_doubled_dash_is_an_empty_subtag() {
    for (text, offset) in [("en-", 3), ("en--US", 3), ("-en", 0), ("en-US-x-", 8), ("x-", 2)] {
        assert_eq!(rejection(text), (offset, ParseErrorKind::EmptySubtag), "{text}");
    }
}

#[test]
fn a_character_outside_letters_digits_and_dash_is_invalid_at_its_own_offset() {
    assert_eq!(rejection("en_US"), (2, ParseErrorKind::InvalidCharacter('_')));
    assert_eq!(rejection("en US"), (2, ParseErrorKind::InvalidCharacter(' ')));
    assert_eq!(rejection("ünicode"), (0, ParseErrorKind::InvalidCharacter('ü')));
}

#[test]
fn a_subtag_of_nine_characters_is_too_long_at_its_start() {
    for (text, offset) in [("abcdefghi", 0), ("en-US-abcdefghi", 6), ("en-x-abcdefghi", 5)] {
        assert_eq!(rejection(text), (offset, ParseErrorKind::SubtagTooLong), "{text}");
    }
}

#[test]
fn a_tag_must_start_with_a_language_or_private_use() {
    for text in ["a-DE", "i-foo", "123"] {
        assert_eq!(rejection(text), (0, misplaced([Expected::Language, Expected::PrivateUse])), "{text}");
    }
}

#[test]
fn a_second_region_is_misplaced_after_the_first() {
    assert_eq!(
        rejection("de-419-DE"),
        (7, misplaced([Expected::Variant, Expected::Singleton, Expected::PrivateUse, Expected::End]))
    );
}

#[test]
fn a_second_script_is_misplaced_after_the_first() {
    assert_eq!(
        rejection("en-Latn-Cyrl"),
        (
            8,
            misplaced([Expected::Region, Expected::Variant, Expected::Singleton, Expected::PrivateUse, Expected::End])
        )
    );
}

#[test]
fn what_is_expected_depends_on_the_components_before() {
    assert_eq!(
        rejection("zh-abc-12"),
        (
            7,
            misplaced([
                Expected::Extlang,
                Expected::Script,
                Expected::Region,
                Expected::Variant,
                Expected::Singleton,
                Expected::PrivateUse,
                Expected::End,
            ])
        )
    );
    assert_eq!(
        rejection("abcd-efg"),
        (
            5,
            misplaced([
                Expected::Script,
                Expected::Region,
                Expected::Variant,
                Expected::Singleton,
                Expected::PrivateUse,
                Expected::End
            ])
        )
    );
    assert_eq!(
        rejection("de-1996-DE"),
        (8, misplaced([Expected::Variant, Expected::Singleton, Expected::PrivateUse, Expected::End]))
    );
}

#[test]
fn private_use_without_subtags_is_empty_at_its_singleton() {
    assert_eq!(rejection("en-x"), (3, ParseErrorKind::EmptyPrivateUse));
    assert_eq!(rejection("x"), (0, ParseErrorKind::EmptyPrivateUse));
}

#[test]
fn an_extension_without_subtags_is_empty_at_its_singleton() {
    for text in ["en-a", "en-a-x-foo", "en-a-b-cc"] {
        assert_eq!(rejection(text), (3, ParseErrorKind::EmptyExtension), "{text}");
    }
}

#[test]
fn a_fourth_extended_language_subtag_is_one_too_many() {
    assert_eq!(rejection("zh-abc-def-ghi-jkl"), (15, ParseErrorKind::TooManyExtlangs));
}

#[test]
fn a_text_past_the_maximum_length_is_too_long() {
    let text = format!("x{}a", "-a".repeat(MAX_LENGTH / 2));
    assert_eq!(text.len(), MAX_LENGTH + 1);
    assert_eq!(rejection(&text), (MAX_LENGTH, ParseErrorKind::TooLong));
}

#[test]
fn a_malformed_subtag_is_reported_before_the_structure_around_it() {
    assert_eq!(rejection("en-a-b_c"), (6, ParseErrorKind::InvalidCharacter('_')));
    assert_eq!(rejection("en-a-"), (5, ParseErrorKind::EmptySubtag));
    assert_eq!(rejection("zh-abc-def-ghi-jk_l"), (17, ParseErrorKind::InvalidCharacter('_')));
}
