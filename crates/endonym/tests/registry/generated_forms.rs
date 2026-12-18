//! Canonical and extlang forms of generated tags against the bundled registry. Each form is its own form and in canonical case, the canonical form of a valid tag is valid, a tag the registry has nothing to replace in is its own canonical form, and a tag is refused exactly when it fails its structure check.

use crate::generator::{tag, valid_tag};
use endonym::{
    registry::{
        BundledRegistry,
        CanonicalFormError,
        LanguageRecord,
        RegionRecord,
        ScriptRecord,
        SubtagRegistry,
        VariantRecord,
        WholeTagRecord,
        canonical_form,
        extlang_form,
        validate,
    },
    tag::{Extension, LanguageTag, ParseErrorKind, StructureError, TagKey},
};
use proptest::prelude::*;
use std::fmt::Display;

/// A failed test case naming `text` and `error`.
fn failure(text: &str, error: impl Display) -> TestCaseError {
    TestCaseError::fail(format!("{text}: {error}"))
}

/// Whether the bundled registry has nothing in `tag` to replace, which is so when neither the whole tag nor any subtag has a `Preferred-Value`, the tag holds no registered extended language, and its extensions are already in order.
fn nothing_to_replace(tag: &LanguageTag) -> bool {
    let registry = BundledRegistry;
    let whole_tag = registry
        .whole_tag(TagKey::new(tag.as_str()))
        .and_then(WholeTagRecord::preferred_value)
        .is_none();
    let Some(normal) = tag.as_normal() else {
        return whole_tag;
    };
    whole_tag
        && registry.language(normal.language()).and_then(LanguageRecord::preferred_value).is_none()
        && normal.extlangs().all(|extlang| registry.extlang(extlang).is_none())
        && normal
            .script()
            .and_then(|script| registry.script(script))
            .and_then(ScriptRecord::preferred_value)
            .is_none()
        && normal
            .region()
            .and_then(|region| registry.region(region))
            .and_then(RegionRecord::preferred_value)
            .is_none()
        && normal
            .variants()
            .all(|variant| registry.variant(variant).and_then(VariantRecord::preferred_value).is_none())
        && normal.extensions().map(|extension| extension.singleton()).is_sorted()
}

proptest! {
    #[test]
    fn the_canonical_form_is_its_own_canonical_form_in_canonical_case(text in tag()) {
        let tag: LanguageTag = text.parse().map_err(|error| failure(&text, error))?;
        match canonical_form(&BundledRegistry, &tag) {
            Ok(canonical) => {
                let again = canonical_form(&BundledRegistry, &canonical).map_err(|error| failure(&text, error))?;
                prop_assert_eq!(again.as_str(), canonical.as_str());
                prop_assert_eq!(canonical.canonical_case().to_string(), canonical.as_str());
                prop_assert_eq!(canonical.check_structure(), Ok(()));
                if let Ok(Some(unicode)) = canonical.unicode_extension() {
                    prop_assert!(unicode.attributes().is_sorted(), "{}", canonical);
                    prop_assert!(unicode.keywords().map(|keyword| keyword.key()).is_sorted(), "{}", canonical);
                }
                if let Ok(Some(transformed)) = canonical.transformed_extension() {
                    prop_assert!(transformed.fields().map(|field| field.separator()).is_sorted(), "{}", canonical);
                }
            }
            Err(error) => prop_assert_eq!(Some(error), tag.check_structure().err().map(CanonicalFormError::Structure)),
        }
    }

    #[test]
    fn the_canonical_form_of_a_valid_tag_is_valid(text in valid_tag()) {
        let tag: LanguageTag = text.parse().map_err(|error| failure(&text, error))?;
        prop_assert_eq!(validate(&BundledRegistry, &tag), Ok(()));
        let canonical = canonical_form(&BundledRegistry, &tag).map_err(|error| failure(&text, error))?;
        prop_assert_eq!(validate(&BundledRegistry, &canonical), Ok(()), "{}", canonical);
    }

    #[test]
    fn a_tag_the_registry_has_nothing_to_replace_in_is_its_own_canonical_form(text in tag()) {
        let tag: LanguageTag = text.parse().map_err(|error| failure(&text, error))?;
        // The `-u-` and `-t-` extensions take an order of their own, which the canonical form property checks.
        let ordered_by_its_document = |extension: Extension<'_>| extension.singleton() == "u" || extension.singleton() == "t";
        prop_assume!(tag.check_structure().is_ok() && nothing_to_replace(&tag) && !tag.extensions().any(ordered_by_its_document));
        let canonical = canonical_form(&BundledRegistry, &tag).map_err(|error| failure(&text, error))?;
        prop_assert_eq!(&canonical, &tag);
        prop_assert_eq!(canonical.as_str(), tag.canonical_case().to_string());
    }

    #[test]
    fn the_extlang_form_is_its_own_extlang_form_with_the_same_canonical_form(text in tag()) {
        let tag: LanguageTag = text.parse().map_err(|error| failure(&text, error))?;
        let form = match extlang_form(&BundledRegistry, &tag) {
            Ok(form) => form,
            Err(error) => {
                let canonical = canonical_form(&BundledRegistry, &tag);
                // The prefix lengthens the canonical form, and can push an unregistered extended language subtag into a reserved position.
                let refused_for_the_prefix = canonical.is_ok()
                    && (matches!(&error, CanonicalFormError::Structure(StructureError::ReservedExtlang { .. }))
                        || matches!(&error, CanonicalFormError::Malformed(malformed) if malformed.kind() == ParseErrorKind::TooLong));
                prop_assert!(refused_for_the_prefix || canonical.err() == Some(error), "{}", text);
                return Ok(());
            }
        };
        let again = extlang_form(&BundledRegistry, &form).map_err(|error| failure(&text, error))?;
        prop_assert_eq!(again.as_str(), form.as_str());
        let canonical_of_form = canonical_form(&BundledRegistry, &form).map_err(|error| failure(&text, error))?;
        let canonical = canonical_form(&BundledRegistry, &tag).map_err(|error| failure(&text, error))?;
        prop_assert_eq!(canonical_of_form.as_str(), canonical.as_str());
    }
}
