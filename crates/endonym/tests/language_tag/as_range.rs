//! Tags generated from the ABNF of RFC 5646 section 2.1 read as RFC 4647 ranges. Each matches itself in any case, and lookup finds it among itself.

use crate::generator::{langtag, private_use_tag, recased};
use endonym::{
    range::{BasicRange, ExtendedRange, LookupTrim, lookup},
    tag::LanguageTag,
};
use proptest::prelude::*;

/// A generated tag, normal or private use, and the same text in another case.
fn tag_in_two_cases() -> impl Strategy<Value = (String, String)> {
    prop_oneof![langtag().prop_map(|tag| tag.text()), private_use_tag()].prop_flat_map(|text| (Just(text.clone()), recased(text)))
}

/// `text` as a tag, or the failure of a test case.
fn tag(text: &str) -> Result<LanguageTag, TestCaseError> {
    text.parse().map_err(|error| TestCaseError::fail(format!("{text}: {error}")))
}

proptest! {
    #[test]
    fn a_tag_matches_itself_as_a_basic_and_an_extended_range_in_any_case((text, other_case) in tag_in_two_cases()) {
        let parsed = tag(&text)?;
        let other = tag(&other_case)?;
        prop_assert!(BasicRange::from(tag(&text)?).matches(&parsed));
        prop_assert!(BasicRange::from(other).matches(&parsed));
        let extended: ExtendedRange = other_case.parse().map_err(|error| TestCaseError::fail(format!("{other_case}: {error}")))?;
        prop_assert!(extended.matches(&parsed));
    }

    #[test]
    fn lookup_of_a_tag_among_itself_returns_it((text, other_case) in tag_in_two_cases()) {
        let parsed = tag(&text)?;
        let range = BasicRange::from(tag(&other_case)?);
        for trim in [LookupTrim::KeepAll, LookupTrim::DropExtensionsAndPrivateUse] {
            prop_assert_eq!(lookup([&range], [&parsed], trim), Some(&parsed));
        }
    }

    #[test]
    fn every_lookup_candidate_of_a_tag_is_a_basic_range_that_matches_it(text in prop_oneof![langtag().prop_map(|tag| tag.text()), private_use_tag()]) {
        let parsed = tag(&text)?;
        let range = BasicRange::from(tag(&text)?);
        for trim in [LookupTrim::KeepAll, LookupTrim::DropExtensionsAndPrivateUse] {
            let mut candidates = range.lookup_candidates(trim).peekable();
            prop_assert!(candidates.peek().is_some());
            for candidate in candidates {
                prop_assert!(BasicRange::parse(candidate.as_str()).is_ok(), "{}", candidate);
                prop_assert!(candidate.matches(&parsed), "{} of {}", candidate, text);
            }
        }
    }
}
