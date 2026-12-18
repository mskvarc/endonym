//! Validity of tags against the bundled registry (RFC 5646 section 2.2.9).

use endonym::{
    registry::{BundledRegistry, Subtag, ValidityError, validate},
    tag::{LanguageTag, StructureError},
};

/// Validity of `text` against the bundled registry.
fn validity(text: &str) -> anyhow::Result<Result<(), ValidityError>> {
    Ok(validate(&BundledRegistry, &LanguageTag::<&str>::try_from(text)?))
}

#[test]
fn tags_of_registered_subtags_are_valid() -> anyhow::Result<()> {
    for text in [
        "de-DE",
        "de-QM",
        "i-default",
        "zh-yue-HK",
        "sl-rozaj-biske-1994",
        "qaa-Qaaa-QM-x-southern",
        "en-US-u-ca-gregory",
    ] {
        assert_eq!(validity(text)?, Ok(()), "{text}");
    }
    Ok(())
}

/// The grandfathered tags are valid as wholes, and a private use tag has no subtags to register (RFC 5646 section 2.2.9).
#[test]
fn grandfathered_and_private_use_tags_are_valid() -> anyhow::Result<()> {
    for text in ["i-klingon", "zh-min-nan", "en-GB-oed", "x-whatever"] {
        assert_eq!(validity(text)?, Ok(()), "{text}");
    }
    Ok(())
}

/// A deprecated subtag stays valid (RFC 5646 section 3.1.6).
#[test]
fn a_deprecated_subtag_is_valid() -> anyhow::Result<()> {
    assert_eq!(validity("en-BU")?, Ok(()));
    assert_eq!(validity("iw")?, Ok(()));
    Ok(())
}

#[test]
fn an_unregistered_subtag_is_named_with_its_type() -> anyhow::Result<()> {
    assert_eq!(
        validity("de-AB")?,
        Err(ValidityError::Unregistered {
            subtag: Subtag::Region("AB".parse()?),
            offset: 3
        })
    );
    assert_eq!(
        validity("xx")?,
        Err(ValidityError::Unregistered {
            subtag: Subtag::Language("xx".parse()?),
            offset: 0
        })
    );
    assert_eq!(
        validity("en-Abcd")?,
        Err(ValidityError::Unregistered {
            subtag: Subtag::Script("Abcd".parse()?),
            offset: 3
        })
    );
    assert_eq!(
        validity("de-abcde")?,
        Err(ValidityError::Unregistered {
            subtag: Subtag::Variant("abcde".parse()?),
            offset: 3
        })
    );
    assert_eq!(
        validity("zh-abc")?,
        Err(ValidityError::Unregistered {
            subtag: Subtag::Extlang("abc".parse()?),
            offset: 3
        })
    );
    Ok(())
}

/// A primary language subtag is no extended language subtag, though both are three letters (RFC 5646 section 2.2.2).
#[test]
fn a_registered_language_is_no_extended_language_subtag() -> anyhow::Result<()> {
    assert_eq!(
        validity("zh-deu")?,
        Err(ValidityError::Unregistered {
            subtag: Subtag::Extlang("deu".parse()?),
            offset: 3
        })
    );
    Ok(())
}

#[test]
fn a_structural_defect_is_reported_before_the_registry_is_read() -> anyhow::Result<()> {
    assert_eq!(
        validity("de-1996-1996")?,
        Err(ValidityError::Structure(StructureError::DuplicateVariant {
            variant: "1996".parse()?,
            offset: 8
        }))
    );
    assert_eq!(
        validity("zh-cmn-yue")?,
        Err(ValidityError::Structure(StructureError::ReservedExtlang {
            extlang: "yue".parse()?,
            offset: 7
        }))
    );
    assert_eq!(
        validity("xx-a-bb-a-cc")?,
        Err(ValidityError::Structure(StructureError::DuplicateSingleton {
            singleton: "a".parse()?,
            offset: 8
        }))
    );
    Ok(())
}

#[test]
fn the_first_unregistered_subtag_in_the_order_of_the_tag_is_reported() -> anyhow::Result<()> {
    assert_eq!(
        validity("xx-Abcd-AB")?,
        Err(ValidityError::Unregistered {
            subtag: Subtag::Language("xx".parse()?),
            offset: 0
        })
    );
    assert_eq!(
        validity("de-Abcd-AB")?,
        Err(ValidityError::Unregistered {
            subtag: Subtag::Script("Abcd".parse()?),
            offset: 3
        })
    );
    Ok(())
}

/// The examples of valid tags in RFC 5646 Appendix A are valid against the registry. Extensions are checked by their own documents, so `en-US-u-islamcal` and the private extensions are valid too.
#[test]
fn the_valid_examples_of_appendix_a_are_valid() -> anyhow::Result<()> {
    for text in [
        "de",
        "fr",
        "ja",
        "i-enochian",
        "zh-Hant",
        "zh-Hans",
        "sr-Cyrl",
        "sr-Latn",
        "zh-cmn-Hans-CN",
        "cmn-Hans-CN",
        "zh-yue-HK",
        "yue-HK",
        "zh-Hans-CN",
        "sr-Latn-RS",
        "sl-rozaj",
        "sl-rozaj-biske",
        "sl-nedis",
        "de-CH-1901",
        "sl-IT-nedis",
        "hy-Latn-IT-arevela",
        "de-DE",
        "en-US",
        "es-419",
        "de-CH-x-phonebk",
        "az-Arab-x-AZE-derbend",
        "x-whatever",
        "qaa-Qaaa-QM-x-southern",
        "de-Qaaa",
        "sr-Latn-QM",
        "sr-Qaaa-RS",
        "en-US-u-islamcal",
        "zh-CN-a-myext-x-private",
        "en-a-myext-b-another",
    ] {
        assert_eq!(validity(text)?, Ok(()), "{text}");
    }
    Ok(())
}

/// "ar-a-aaa-b-bbb-a-ccc" is well-formed but invalid, since the singleton 'a' repeats (RFC 5646 Appendix A).
#[test]
fn the_invalid_example_of_appendix_a_repeats_a_singleton() -> anyhow::Result<()> {
    assert_eq!(
        validity("ar-a-aaa-b-bbb-a-ccc")?,
        Err(ValidityError::Structure(StructureError::DuplicateSingleton {
            singleton: "a".parse()?,
            offset: 15
        }))
    );
    Ok(())
}
