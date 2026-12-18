//! Text generated from the ABNF of RFC 5646 section 2.1 and RFC 4647 sections 2.1 and 2.2, and text near it that the grammar may refuse.

use endonym_grammar::tag::Grandfathered;
use proptest::{collection::vec, option, prelude::*, sample::select};
use std::ops::Range;

/// `subtags`, each written after a `-`, at the end of `text`.
fn push_led<'s>(text: &mut String, subtags: impl IntoIterator<Item = &'s String>) {
    for subtag in subtags {
        text.push('-');
        text.push_str(subtag);
    }
}

/// A well-formed `langtag` in mixed case, with up to three extended language subtags, a repeated variant and a repeated singleton among its possibilities.
fn langtag() -> impl Strategy<Value = String> {
    let language = prop_oneof![("[a-zA-Z]{2,3}", vec("[a-zA-Z]{3}", 0..=3)), ("[a-zA-Z]{4,8}", Just(Vec::new()))];
    let region = prop_oneof!["[a-zA-Z]{2}", "[0-9]{3}"];
    let variant = prop_oneof!["[a-zA-Z0-9]{5,8}", "[0-9][a-zA-Z0-9]{3}", Just("1996".to_owned())];
    let extension = ("[0-9a-wyzA-WYZ]", vec("[a-zA-Z0-9]{2,8}", 1..4));
    let private_use = prop_oneof![Just(Vec::new()), vec("[a-zA-Z0-9]{1,8}", 1..4)];
    (
        language,
        option::of("[a-zA-Z]{4}"),
        option::of(region),
        vec(variant, 0..4),
        vec(extension, 0..4),
        private_use,
    )
        .prop_map(|((language, extlangs), script, region, variants, extensions, private_use)| {
            let mut text = language;
            push_led(&mut text, extlangs.iter().chain(&script).chain(&region).chain(&variants));
            for (singleton, subtags) in &extensions {
                text.push('-');
                text.push_str(singleton);
                push_led(&mut text, subtags);
            }
            if !private_use.is_empty() {
                text.push_str("-x");
                push_led(&mut text, &private_use);
            }
            text
        })
}

/// A well-formed `privateuse` tag, made of `x` in either case and one to five private use subtags.
fn private_use_tag() -> impl Strategy<Value = String> {
    ("[xX]", vec("[a-zA-Z0-9]{1,8}", 1..6)).prop_map(|(mut text, subtags)| {
        push_led(&mut text, &subtags);
        text
    })
}

/// One of the 26 grandfathered tags, as the registry spells it or in uppercase.
fn grandfathered_tag() -> impl Strategy<Value = String> {
    (select(&Grandfathered::ALL[..]), any::<bool>()).prop_map(|(tag, uppercase)| {
        if uppercase {
            tag.as_str().to_ascii_uppercase()
        } else {
            tag.as_str().to_owned()
        }
    })
}

/// A well-formed language tag of any of the three kinds.
pub(crate) fn tag() -> impl Strategy<Value = String> {
    prop_oneof![8 => langtag(), 1 => private_use_tag(), 1 => grandfathered_tag()]
}

/// Text near a language tag. Each value is a tag, short text of tag characters and a few others, or subtags of any length from none to nine.
pub(crate) fn near_tag() -> impl Strategy<Value = String> {
    prop_oneof![tag(), "[a-zA-Z0-9_ é-]{0,16}", "[a-zA-Z]{0,3}(-[a-zA-Z0-9]{0,9}){0,5}", any::<String>(),]
}

/// The subtags of a range other than `*`, the first of letters and `later` more of letters and digits.
fn range_subtags(later: Range<usize>) -> impl Strategy<Value = Vec<String>> {
    ("[a-zA-Z]{1,8}", vec("[a-zA-Z0-9]{1,8}", later)).prop_map(|(first, later)| [vec![first], later].concat())
}

/// A basic language range (RFC 4647 section 2.1), which is `*` or subtags.
pub(crate) fn basic_range() -> impl Strategy<Value = String> {
    prop_oneof![1 => Just("*".to_owned()), 9 => range_subtags(0..6).prop_map(|subtags| subtags.join("-"))]
}

/// An extended language range (RFC 4647 section 2.2), made of subtags with any of them replaced by `*`.
pub(crate) fn extended_range() -> impl Strategy<Value = String> {
    range_subtags(0..6)
        .prop_flat_map(|subtags| {
            let count = subtags.len();
            (Just(subtags), vec(any::<bool>(), count))
        })
        .prop_map(|(subtags, wildcards)| {
            let subtags: Vec<String> = subtags
                .into_iter()
                .zip(wildcards)
                .map(|(subtag, wildcard)| if wildcard { "*".to_owned() } else { subtag })
                .collect();
            subtags.join("-")
        })
}

/// Text near a language range. Each value is a range, short text of range characters and a few others, or subtags and wildcards of any length from none to nine.
pub(crate) fn near_range() -> impl Strategy<Value = String> {
    prop_oneof![
        basic_range(),
        extended_range(),
        "[a-zA-Z0-9*_ -]{0,16}",
        "(\\*|[a-zA-Z0-9]{0,9})(-(\\*|[a-zA-Z0-9]{0,9})){0,5}",
        any::<String>(),
    ]
}
