//! Tags generated from the ABNF of RFC 5646 section 2.1 read as the parts they were generated from, keep their text, and compare and take their canonical case regardless of the case they were written in.

use crate::{
    generator::{Langtag, langtag, private_use_tag, recased},
    parts::{Parts, parts_of},
};
use endonym::tag::{LanguageTag, StructureError};
use proptest::prelude::*;
use std::hash::{BuildHasher, RandomState};

/// `subtags` in lowercase, the case the typed values of a tag hold.
fn lowercase(subtags: &[String]) -> Vec<String> {
    subtags.iter().map(|subtag| subtag.to_ascii_lowercase()).collect()
}

/// `subtag` in titlecase.
fn titlecase(subtag: &str) -> String {
    let lowercase = subtag.to_ascii_lowercase();
    let (first, rest) = lowercase.split_at(1);
    format!("{}{rest}", first.to_ascii_uppercase())
}

/// The parts a generated tag reads as, each value in the case RFC 5646 section 2.1.1 recommends.
fn expected_parts(tag: &Langtag) -> Parts {
    Parts {
        language: tag.language.to_ascii_lowercase(),
        extlangs: lowercase(&tag.extlangs),
        script: tag.script.as_deref().map(titlecase),
        region: tag.region.as_ref().map(|region| region.to_ascii_uppercase()),
        variants: lowercase(&tag.variants),
        extensions: tag
            .extensions
            .iter()
            .map(|(singleton, subtags)| (singleton.to_ascii_lowercase(), lowercase(subtags)))
            .collect(),
        private_use: lowercase(&tag.private_use),
    }
}

/// The first of `subtags` equal to one before it, compared regardless of case.
fn first_repeat<S: AsRef<str>>(subtags: &[S]) -> Option<&S> {
    subtags.iter().enumerate().find_map(|(index, subtag)| {
        subtags
            .iter()
            .take(index)
            .any(|earlier| earlier.as_ref().eq_ignore_ascii_case(subtag.as_ref()))
            .then_some(subtag)
    })
}

/// The kind and the subtag, in lowercase, that a structural defect names, without its offset.
fn named(error: &StructureError) -> (&'static str, String) {
    match error {
        StructureError::ReservedExtlang { extlang, .. } => ("reserved extlang", extlang.to_string()),
        StructureError::DuplicateVariant { variant, .. } => ("duplicate variant", variant.to_string()),
        StructureError::DuplicateSingleton { singleton, .. } => ("duplicate singleton", singleton.to_string()),
        other => ("unknown", format!("{other:?}")),
    }
}

/// The byte offset in the tag where a structural defect starts; `None` for a kind of defect this test does not know.
fn offset_of(error: &StructureError) -> Option<usize> {
    match error {
        StructureError::ReservedExtlang { offset, .. }
        | StructureError::DuplicateVariant { offset, .. }
        | StructureError::DuplicateSingleton { offset, .. } => Some(*offset),
        _other => None,
    }
}

/// The first defect of a generated tag, found from its parts in the order of the tag, as [`named`] names it.
fn expected_structure(tag: &Langtag) -> Result<(), (&'static str, String)> {
    let singletons: Vec<&str> = tag.extensions.iter().map(|(singleton, _)| singleton.as_str()).collect();
    if let Some(extlang) = tag.extlangs.get(1) {
        Err(("reserved extlang", extlang.to_ascii_lowercase()))
    } else if let Some(variant) = first_repeat(&tag.variants) {
        Err(("duplicate variant", variant.to_ascii_lowercase()))
    } else if let Some(singleton) = first_repeat(&singletons) {
        Err(("duplicate singleton", singleton.to_ascii_lowercase()))
    } else {
        Ok(())
    }
}

proptest! {
    #[test]
    fn a_generated_langtag_reads_as_its_parts(tag in langtag()) {
        let text = tag.text();
        let parsed = LanguageTag::parse(text.as_str()).map_err(|rejected| TestCaseError::fail(format!("{text}: {rejected}")))?;
        if let Some(grandfathered) = parsed.as_grandfathered() {
            prop_assert!(grandfathered.as_str().eq_ignore_ascii_case(&text));
        } else {
            let normal = parsed.as_normal().ok_or_else(|| TestCaseError::fail(format!("{text} is not normal")))?;
            prop_assert_eq!(parts_of(&normal), expected_parts(&tag));
            let structure = parsed.check_structure();
            prop_assert_eq!(structure.map_err(|error| named(&error)), expected_structure(&tag));
            if let Err(error) = &structure {
                let offset = offset_of(error).ok_or_else(|| TestCaseError::fail(format!("{text}: {error:?} has no offset")))?;
                let (_, at) = text
                    .split_at_checked(offset)
                    .ok_or_else(|| TestCaseError::fail(format!("{text}: {error:?} is off a character boundary")))?;
                let at = at.to_ascii_lowercase();
                prop_assert!(at.starts_with(&named(error).1), "{}: {:?} at {}", text, error, offset);
            }
        }
    }

    #[test]
    fn a_parsed_tag_displays_as_its_text(text in prop_oneof![langtag().prop_map(|tag| tag.text()), private_use_tag()]) {
        let parsed: LanguageTag = text.parse().map_err(|error| TestCaseError::fail(format!("{text}: {error}")))?;
        prop_assert_eq!(parsed.to_string(), text.as_str());
        prop_assert_eq!(format!("{parsed:?}"), format!("{text:?}"));
        prop_assert_eq!(parsed.to_string().parse::<LanguageTag>().map(|again| again.as_str().to_owned()), Ok(text));
    }

    #[test]
    fn a_tag_in_another_case_is_equal_hashes_equal_and_orders_the_same(
        (first, first_recased, second, second_recased) in (langtag(), langtag()).prop_flat_map(|(first, second)| {
            let (first, second) = (first.text(), second.text());
            (Just(first.clone()), recased(first), Just(second.clone()), recased(second))
        })
    ) {
        let state = RandomState::new();
        let parse = |text: &str| LanguageTag::parse(text.to_owned()).map_err(|rejected| TestCaseError::fail(rejected.to_string()));
        let (first, first_recased, second, second_recased) = (parse(&first)?, parse(&first_recased)?, parse(&second)?, parse(&second_recased)?);
        prop_assert_eq!(&first, &first_recased);
        prop_assert_eq!(state.hash_one(&first), state.hash_one(&first_recased));
        prop_assert_eq!(first.cmp(&second), first_recased.cmp(&second_recased));
        prop_assert_eq!(first == second, first_recased == second_recased);
    }

    #[test]
    fn the_canonical_case_is_idempotent_and_ignores_the_case_written(
        (text, other_case) in prop_oneof![langtag().prop_map(|tag| tag.text()), private_use_tag()].prop_flat_map(|text| (Just(text.clone()), recased(text)))
    ) {
        let tag: LanguageTag = text.parse().map_err(|error| TestCaseError::fail(format!("{text}: {error}")))?;
        let other: LanguageTag = other_case.parse().map_err(|error| TestCaseError::fail(format!("{other_case}: {error}")))?;
        let canonical = tag.to_canonical_case();
        let twice = canonical.to_canonical_case();
        let from_other_case = other.to_canonical_case();
        prop_assert_eq!(twice.as_str(), canonical.as_str());
        prop_assert_eq!(from_other_case.as_str(), canonical.as_str());
        prop_assert!(canonical.as_str().eq_ignore_ascii_case(&text));
        prop_assert_eq!(canonical, tag);
    }
}
