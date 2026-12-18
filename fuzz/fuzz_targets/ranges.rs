//! Parses any text as basic and extended ranges, and runs matching, filtering and lookup of the ranges before a `|` against the tags after it (`,` between items). It checks that nothing panics, that matching agrees with RFC 4647 sections 3.3.1 and 3.3.2 restated step by step, that filtering returns each matching tag once in priority order, and that lookup finds what a search through every candidate finds.
#![no_main]

use endonym::{
    range::{BasicRange, ExtendedRange, LookupTrim, filter_basic, filter_extended, lookup},
    tag::LanguageTag,
};
use libfuzzer_sys::fuzz_target;
use std::{fmt::Display, ptr};

fuzz_target!(|text: &str| {
    check_range_text(text);
    let (ranges, tags) = text.split_once('|').unwrap_or((text, text));
    let basic: Vec<BasicRange<&str>> = ranges.split(',').filter_map(|range| BasicRange::try_from(range).ok()).collect();
    let extended: Vec<ExtendedRange<&str>> = ranges.split(',').filter_map(|range| ExtendedRange::try_from(range).ok()).collect();
    let tags: Vec<LanguageTag<&str>> = tags.split(',').filter_map(|tag| LanguageTag::try_from(tag).ok()).collect();
    tags.iter().for_each(check_tag_as_range);
    check_filtering(
        &basic,
        &tags,
        BasicRange::matches,
        |range, tag| basic_oracle(range.as_str(), tag.as_str()),
        |ranges, tags| filter_basic(ranges, tags).collect(),
    );
    check_filtering(
        &extended,
        &tags,
        ExtendedRange::matches,
        |range, tag| extended_oracle(range.as_str(), tag.as_str()),
        |ranges, tags| filter_extended(ranges, tags).collect(),
    );
    check_lookup(&basic, &tags);
});

/// A text accepted as a basic range is an extended range, both spell it back, and a refusal points at a character boundary.
fn check_range_text(text: &str) {
    let basic = BasicRange::<&str>::try_from(text);
    let extended = ExtendedRange::<&str>::try_from(text);
    if let Err(error) = basic {
        assert!(text.is_char_boundary(error.offset()), "{text:?}: {error}");
    }
    if let Err(error) = extended {
        assert!(text.is_char_boundary(error.offset()), "{text:?}: {error}");
    }
    if let Ok(range) = basic {
        assert!(extended.is_ok(), "{text:?} is basic but not extended");
        assert_eq!(range.to_string(), text);
        for trim in [LookupTrim::KeepAll, LookupTrim::DropExtensionsAndPrivateUse] {
            check_candidates(&range, trim);
        }
    }
    if let Ok(range) = extended {
        assert_eq!(range.to_string(), text);
    }
}

/// Each candidate is a basic range, a prefix of the one before it ending where a subtag ends, and none ends in a singleton but the first.
fn check_candidates(range: &BasicRange<&str>, trim: LookupTrim) {
    let candidates: Vec<BasicRange<&str>> = range.lookup_candidates(trim).collect();
    assert_eq!(candidates.is_empty(), range.is_wildcard(), "{range}");
    for (longer, shorter) in candidates.iter().zip(candidates.iter().skip(1)) {
        let (longer, shorter) = (longer.as_str(), shorter.as_str());
        assert!(
            longer.strip_prefix(shorter).is_some_and(|rest| rest.starts_with('-')),
            "{range}: {longer} then {shorter}"
        );
        assert!(shorter.rsplit('-').next().is_some_and(|last| last.len() > 1), "{range}: {shorter}");
    }
    for candidate in &candidates {
        assert!(BasicRange::<&str>::try_from(candidate.as_str()).is_ok(), "{range}: {candidate}");
        assert!(range.as_str().starts_with(candidate.as_str()), "{range}: {candidate}");
    }
}

/// A tag is a basic and an extended range that matches it, and lookup finds it among itself.
fn check_tag_as_range(tag: &LanguageTag<&str>) {
    let basic = BasicRange::from(*tag);
    assert!(basic.matches(tag), "{tag}");
    let extended = ExtendedRange::<&str>::try_from(tag.as_str());
    assert!(extended.is_ok_and(|extended| extended.matches(tag)), "{tag}: {extended:?}");
    for trim in [LookupTrim::KeepAll, LookupTrim::DropExtensionsAndPrivateUse] {
        assert!(lookup([&basic], [tag], trim).is_some(), "{tag}");
    }
}

/// Matching agrees with `oracle`, and filtering returns the tags some range matches, each once, in priority order and then input order.
fn check_filtering<'t, R: Display>(
    ranges: &[R],
    tags: &'t [LanguageTag<&'t str>],
    range_matches: impl Fn(&R, &LanguageTag<&'t str>) -> bool,
    oracle: impl Fn(&R, &LanguageTag<&'t str>) -> bool,
    filter: impl Fn(&[R], &'t [LanguageTag<&'t str>]) -> Vec<&'t LanguageTag<&'t str>>,
) {
    let mut expected = Vec::new();
    for range in ranges {
        for (position, tag) in tags.iter().enumerate() {
            let matched = range_matches(range, tag);
            assert_eq!(matched, oracle(range, tag), "{range} against {tag}");
            if matched && !expected.contains(&Some(position)) {
                expected.push(Some(position));
            }
        }
    }
    // A tag that is not one of the input tags has no position, which no expected position equals.
    let found: Vec<Option<usize>> = filter(ranges, tags)
        .into_iter()
        .map(|found| tags.iter().position(|tag| ptr::eq(tag, found)))
        .collect();
    assert_eq!(found, expected);
}

/// Lookup returns the first available tag equal to a candidate, range by range; with extensions and private use dropped it returns an available tag or nothing.
fn check_lookup(ranges: &[BasicRange<&str>], tags: &[LanguageTag<&str>]) {
    let expected = ranges
        .iter()
        .flat_map(|range| range.lookup_candidates(LookupTrim::KeepAll))
        .find_map(|candidate| tags.iter().find(|tag| tag.as_str().eq_ignore_ascii_case(candidate.as_str())));
    let found = lookup(ranges, tags, LookupTrim::KeepAll);
    assert!(found.map(ptr::from_ref) == expected.map(ptr::from_ref), "{found:?} instead of {expected:?}");
    if let Some(found) = lookup(ranges, tags, LookupTrim::DropExtensionsAndPrivateUse) {
        assert!(tags.iter().any(|tag| ptr::eq(tag, found)));
    }
}

/// Whether `range` matches `tag` by RFC 4647 section 3.3.1 as written, which holds for `*` and for a range that equals the tag or a prefix of it followed by `-`, case-insensitively.
fn basic_oracle(range: &str, tag: &str) -> bool {
    let (range, tag) = (range.to_ascii_lowercase(), tag.to_ascii_lowercase());
    range == "*" || tag == range || tag.starts_with(&format!("{range}-"))
}

/// RFC 4647 section 3.3.2 as written, step by step over subtag lists.
fn extended_oracle(range: &str, tag: &str) -> bool {
    let range: Vec<String> = range.split('-').map(str::to_ascii_lowercase).collect();
    let tag: Vec<String> = tag.split('-').map(str::to_ascii_lowercase).collect();
    if !range.first().is_some_and(|first| first == "*" || Some(first) == tag.first()) {
        return false;
    }
    let (mut r, mut t) = (1, 1);
    while let Some(range_subtag) = range.get(r) {
        if range_subtag == "*" {
            r += 1;
            continue;
        }
        let Some(tag_subtag) = tag.get(t) else {
            return false;
        };
        if range_subtag == tag_subtag {
            r += 1;
            t += 1;
        } else if tag_subtag.len() == 1 {
            return false;
        } else {
            t += 1;
        }
    }
    true
}
