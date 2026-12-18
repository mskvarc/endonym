//! Puts every accepted tag into canonical and extlang form against the bundled registry, validates it, asks for advice on it, and builds a normal tag again from its parts. Nothing panics. Each form is in canonical case, passes the structure check and is its own form, and the extlang form has the canonical form of the tag. A form is refused only for a structural defect of the tag, a prefix that pushes an unregistered extended language into a reserved position, or the length limit. The canonical form of a valid tag is valid, advice is refused exactly for the structural defect of the tag, and parts read from a tag build its canonical case with the extensions in order.
#![no_main]

use endonym::{
    build::{BuildError, ExtensionParts, TagParts},
    registry::{BundledRegistry, CanonicalFormError, advise, canonical_form, extlang_form, validate},
    subtag::{ExtensionSubtag, Singleton},
    tag::{LanguageTag, NormalTag, ParseErrorKind, StructureError},
};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|text: &str| {
    let Ok(tag) = LanguageTag::parse(text) else {
        return;
    };
    let canonical = check_canonical_form(&tag);
    check_extlang_form(&tag, canonical.as_ref());
    check_validity(&tag, canonical.as_ref());
    check_advice(&tag);
    if let Some(normal) = tag.as_normal() {
        check_rebuilt(&tag, &normal);
    }
});

/// The canonical form of `tag` is in canonical case, valid in structure and its own canonical form; a refusal is the tag's structural defect or the length limit.
fn check_canonical_form(tag: &LanguageTag<&str>) -> Option<LanguageTag> {
    match canonical_form(&BundledRegistry, tag) {
        Ok(canonical) => {
            assert_form(tag, &canonical);
            let again = canonical_form(&BundledRegistry, &canonical);
            assert_eq!(again.as_ref().map(LanguageTag::as_str), Ok(canonical.as_str()), "{tag}");
            Some(canonical)
        }
        Err(error) => {
            match tag.check_structure() {
                Err(structure) => assert_eq!(error, CanonicalFormError::Structure(structure), "{tag}"),
                Ok(()) => assert!(is_too_long(error), "{tag}: {error}"),
            }
            None
        }
    }
}

/// The extlang form of `tag` is in canonical case, valid in structure, its own extlang form, and has `canonical` as its canonical form; it is refused when the canonical form is, or when the prefix pushes an unregistered extended language into a reserved position.
fn check_extlang_form(tag: &LanguageTag<&str>, canonical: Option<&LanguageTag>) {
    match (extlang_form(&BundledRegistry, tag), canonical) {
        (Ok(form), Some(canonical)) => {
            assert_form(tag, &form);
            let again = extlang_form(&BundledRegistry, &form);
            assert_eq!(again.as_ref().map(LanguageTag::as_str), Ok(form.as_str()), "{tag}");
            let canonical_of_form = canonical_form(&BundledRegistry, &form);
            assert_eq!(canonical_of_form.as_ref().map(LanguageTag::as_str), Ok(canonical.as_str()), "{tag}");
        }
        (Err(error), Some(canonical)) => {
            let reserved = matches!(error, CanonicalFormError::Structure(StructureError::ReservedExtlang { .. }));
            let one_extlang = canonical.as_normal().is_some_and(|normal| normal.extlangs().len() == 1);
            assert!((reserved && one_extlang) || is_too_long(error), "{tag}: {error}");
        }
        (form, None) => assert!(form.is_err(), "{tag}: an extlang form {form:?} without a canonical form"),
    }
}

/// Whether `error` refuses a form for outgrowing the length limit.
fn is_too_long(error: CanonicalFormError) -> bool {
    matches!(error, CanonicalFormError::Malformed(malformed) if malformed.kind() == ParseErrorKind::TooLong)
}

/// `form`, a form of `tag`, is in canonical case and passes the structure check.
fn assert_form(tag: &LanguageTag<&str>, form: &LanguageTag) {
    assert_eq!(form.canonical_case().to_string(), form.as_str(), "{tag}");
    assert_eq!(form.check_structure(), Ok(()), "{tag}");
}

/// The canonical form of a valid `tag` is valid too, because every preferred value the registry puts in place is registered.
fn check_validity(tag: &LanguageTag<&str>, canonical: Option<&LanguageTag>) {
    if let (Ok(()), Some(canonical)) = (validate(&BundledRegistry, tag), canonical) {
        assert_eq!(validate(&BundledRegistry, canonical), Ok(()), "{tag}: {canonical}");
    }
}

/// Advice on `tag` is refused exactly for its structural defect.
fn check_advice(tag: &LanguageTag<&str>) {
    assert_eq!(advise(&BundledRegistry, tag).err(), tag.check_structure().err(), "{tag}");
}

/// The extensions of `normal`, each its singleton and subtags.
fn extensions(normal: &NormalTag<'_>) -> Vec<(Singleton, Vec<ExtensionSubtag>)> {
    normal
        .extensions()
        .map(|extension| (extension.singleton(), extension.subtags().collect()))
        .collect()
}

/// The parts of `normal` built again make the canonical case of `tag` with the extensions in order, or are refused for the structural defect of `tag`.
fn check_rebuilt(tag: &LanguageTag<&str>, normal: &NormalTag<'_>) {
    if normal.extlangs().len() > 1 {
        return;
    }
    let mut in_order = extensions(normal);
    let built = TagParts::builder()
        .language(normal.language())
        .maybe_extlang(normal.extlangs().next())
        .maybe_script(normal.script())
        .maybe_region(normal.region())
        .variants(normal.variants().collect::<Vec<_>>())
        .extensions(
            in_order
                .iter()
                .map(|(singleton, subtags)| ExtensionParts::new(*singleton, subtags.clone()))
                .collect::<Vec<_>>(),
        )
        .private_use(normal.private_use().into_iter().flat_map(|section| section.subtags()).collect::<Vec<_>>())
        .build()
        .to_tag();
    let structure = tag.check_structure();
    let built = match built {
        Ok(built) => built,
        Err(error) => {
            let structural = matches!(error, BuildError::Structure(_)) && structure.is_err();
            let too_long = matches!(error, BuildError::Malformed(malformed) if malformed.kind() == ParseErrorKind::TooLong);
            assert!(structural || too_long, "{tag}: {error} for a structure check of {structure:?}");
            return;
        }
    };
    assert_eq!(structure, Ok(()), "{tag}: built {built}");
    assert_form(tag, &built);
    let rebuilt = built.as_normal();
    in_order.sort_by_key(|(singleton, _)| *singleton);
    assert_eq!(rebuilt.as_ref().map(extensions), Some(in_order), "{tag}: built {built}");
    assert_eq!(
        rebuilt.map(|rebuilt| rebuilt.variants().collect::<Vec<_>>()),
        Some(normal.variants().collect()),
        "{tag}: built {built}"
    );
    if normal.extensions().map(|extension| extension.singleton()).is_sorted() {
        assert_eq!(built.as_str(), tag.canonical_case().to_string(), "{tag}");
    }
}
