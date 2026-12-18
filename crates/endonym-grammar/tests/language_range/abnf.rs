//! Ranges generated from the ABNF of RFC 4647 sections 2.1 and 2.2 parse, every basic range is an extended range, and a range broken in one subtag is refused where that subtag breaks.

use endonym_grammar::range::{ParseError, ParseErrorKind, parse_basic_range, parse_extended_range};
use proptest::{collection::vec, prelude::*, sample::select};
use std::ops::Range;

/// Each defect a subtag can have, as the subtag written in its place, how far into it the defect lies, and the kind it is refused with.
const DEFECTS: [(&str, usize, ParseErrorKind); 3] = [
    ("", 0, ParseErrorKind::EmptySubtag),
    ("abcdefghi", 0, ParseErrorKind::SubtagTooLong),
    ("a_b", 1, ParseErrorKind::InvalidCharacter('_')),
];

/// The subtags of a range other than `*`, the first of letters and then `later` more of letters and digits.
fn subtags(later: Range<usize>) -> impl Strategy<Value = Vec<String>> {
    ("[a-zA-Z]{1,8}", vec("[a-zA-Z0-9]{1,8}", later)).prop_map(|(first, later)| [vec![first], later].concat())
}

/// `language-range`, which is `*` or subtags.
fn basic_range() -> impl Strategy<Value = String> {
    prop_oneof![1 => Just("*".to_owned()), 9 => subtags(0..6).prop_map(|subtags| subtags.join("-"))]
}

/// `extended-language-range`, which is subtags with any of them replaced by `*`.
fn extended_range() -> impl Strategy<Value = String> {
    subtags(0..6)
        .prop_flat_map(|subtags| {
            let count = subtags.len();
            (Just(subtags), vec(any::<bool>(), count))
        })
        .prop_map(|(subtags, wildcards)| {
            subtags
                .into_iter()
                .zip(wildcards)
                .map(|(subtag, wildcard)| if wildcard { "*".to_owned() } else { subtag })
                .collect::<Vec<_>>()
                .join("-")
        })
}

/// The offset and kind of a refusal.
fn refusal(result: Result<(), ParseError>) -> Option<(usize, ParseErrorKind)> {
    result.err().map(|error| (error.offset(), error.kind()))
}

proptest! {
    #[test]
    fn a_generated_basic_range_is_a_basic_and_an_extended_range(text in basic_range()) {
        prop_assert_eq!(parse_basic_range(&text), Ok(()));
        prop_assert_eq!(parse_extended_range(&text), Ok(()));
        prop_assert_eq!(parse_basic_range(&text.to_ascii_uppercase()), Ok(()));
    }

    #[test]
    fn a_generated_extended_range_is_a_basic_range_only_without_a_star_among_other_subtags(text in extended_range()) {
        prop_assert_eq!(parse_extended_range(&text), Ok(()));
        let star_among_others = text != "*" && text.split('-').any(|subtag| subtag == "*");
        prop_assert_eq!(parse_basic_range(&text).is_ok(), !star_among_others);
    }

    #[test]
    fn a_range_broken_in_one_subtag_is_refused_where_it_breaks(
        (subtags, index, (broken, within, kind)) in subtags(1..6).prop_flat_map(|subtags| {
            let count = subtags.len();
            (Just(subtags), 0..count, select(DEFECTS.as_slice()))
        })
    ) {
        let offset: usize = subtags.iter().take(index).map(|subtag| subtag.len() + 1).sum();
        let expected = (offset + within, kind);
        let text = subtags
            .iter()
            .enumerate()
            .map(|(position, subtag)| if position == index { broken } else { subtag.as_str() })
            .collect::<Vec<_>>()
            .join("-");
        prop_assert_eq!(refusal(parse_basic_range(&text)), Some(expected));
        prop_assert_eq!(refusal(parse_extended_range(&text)), Some(expected));
    }
}
