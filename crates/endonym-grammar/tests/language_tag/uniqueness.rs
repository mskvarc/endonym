//! Repeated variants and singletons, recorded by the parse without rejecting the tag.

use endonym_grammar::tag::{SubtagUniqueness, parse_language_tag};

/// Whether a variant or a singleton of `text` repeats, as its parse records it; `text` must be a well-formed tag.
fn uniqueness(text: &str) -> SubtagUniqueness {
    parse_language_tag(text).unwrap_or_else(|error| panic!("{text}: {error}")).uniqueness()
}

#[test]
fn a_tag_without_repeats_is_unique() {
    assert_eq!(uniqueness("en-US"), SubtagUniqueness::Unique);
}

#[test]
fn a_repeated_variant_parses_as_duplicated() {
    assert_eq!(uniqueness("de-1996-1996"), SubtagUniqueness::Duplicated);
    assert_eq!(uniqueness("sl-rozaj-biske-ROZAJ"), SubtagUniqueness::Duplicated);
}

#[test]
fn a_repeated_singleton_parses_as_duplicated() {
    assert_eq!(uniqueness("ar-a-aaa-b-bbb-a-ccc"), SubtagUniqueness::Duplicated);
    assert_eq!(uniqueness("en-a-aa-A-bb"), SubtagUniqueness::Duplicated);
}

#[test]
fn extended_language_subtags_in_reserved_positions_leave_the_tag_unique() {
    assert_eq!(uniqueness("zh-abc-def-ghi"), SubtagUniqueness::Unique);
    assert_eq!(uniqueness("zh-cmn-yue"), SubtagUniqueness::Unique);
}

#[test]
fn repeats_inside_extensions_and_private_use_are_allowed() {
    for text in ["en-a-bb-bb", "en-x-a-a", "en-a-bb-x-a-cc", "x-abc-abc"] {
        assert_eq!(uniqueness(text), SubtagUniqueness::Unique, "{text}");
    }
}

#[test]
fn grandfathered_tags_are_unique() {
    assert_eq!(uniqueness("zh-min-nan"), SubtagUniqueness::Unique);
}
