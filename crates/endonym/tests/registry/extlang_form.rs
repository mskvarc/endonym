//! Extlang form (RFC 5646 section 4.5) against the bundled registry.

use endonym::{
    registry::{BundledRegistry, CanonicalFormError, extlang_form},
    tag::{LanguageTag, MAX_LENGTH, ParseErrorKind, StructureError},
};

/// The extlang form of `text` against the bundled registry, as text.
fn extlang(text: &str) -> anyhow::Result<String> {
    Ok(extlang_form(&BundledRegistry, &LanguageTag::<&str>::try_from(text)?)?.to_string())
}

/// "hak-CN" has the primary language 'hak', an extlang with the Prefix 'zh', so its extlang form is "zh-hak-CN" (RFC 5646 section 4.5).
#[test]
fn a_primary_language_that_is_also_an_extended_language_gets_its_prefix() -> anyhow::Result<()> {
    assert_eq!(extlang("hak-CN")?, "zh-hak-CN");
    assert_eq!(extlang("yue-HK")?, "zh-yue-HK");
    assert_eq!(extlang("ase")?, "sgn-ase");
    assert_eq!(extlang("apc")?, "ar-apc");
    assert_eq!(extlang("cmn-Hans-CN")?, "zh-cmn-Hans-CN");
    Ok(())
}

/// The tag is first put in canonical form, and prepending the prefix can restore a subtag that canonicalization removed (RFC 5646 section 4.5).
#[test]
fn the_form_starts_from_the_canonical_form() -> anyhow::Result<()> {
    assert_eq!(extlang("zh-yue-HK")?, "zh-yue-HK");
    assert_eq!(extlang("ZH-hak-cn")?, "zh-hak-CN");
    assert_eq!(extlang("zh-hakka")?, "zh-hak");
    assert_eq!(extlang("sgn-US")?, "sgn-ase");
    assert_eq!(extlang("ar-ajp")?, "ar-apc");
    assert_eq!(extlang("en-BU")?, "en-MM");
    Ok(())
}

#[test]
fn a_tag_whose_primary_language_is_no_extended_language_keeps_its_canonical_form() -> anyhow::Result<()> {
    assert_eq!(extlang("en-US")?, "en-US");
    assert_eq!(extlang("zh-Hant-TW")?, "zh-Hant-TW");
    assert_eq!(extlang("i-default")?, "i-default");
    assert_eq!(extlang("x-hak")?, "x-hak");
    Ok(())
}

#[test]
fn a_tag_without_a_canonical_form_has_no_extlang_form() -> anyhow::Result<()> {
    let error = extlang_form(&BundledRegistry, &LanguageTag::<&str>::try_from("hak-1996-1996")?).err();
    assert_eq!(
        error,
        Some(CanonicalFormError::Structure(StructureError::DuplicateVariant {
            variant: "1996".parse()?,
            offset: 9
        }))
    );
    Ok(())
}

/// The prefix pushes an unregistered extended language into the second position, which is reserved (RFC 5646 section 2.2.2 rule 4).
#[test]
fn a_prefix_that_pushes_an_extended_language_into_a_reserved_position_is_refused() -> anyhow::Result<()> {
    let error = extlang_form(&BundledRegistry, &LanguageTag::<&str>::try_from("hak-abc")?).err();
    assert_eq!(
        error,
        Some(CanonicalFormError::Structure(StructureError::ReservedExtlang {
            extlang: "abc".parse()?,
            offset: 7
        }))
    );
    Ok(())
}

#[test]
fn a_form_longer_than_the_limit_is_refused() -> anyhow::Result<()> {
    let text = format!("hak-x{}", "-a".repeat(32_765));
    assert_eq!(text.len(), MAX_LENGTH);
    let error = extlang_form(&BundledRegistry, &LanguageTag::<&str>::try_from(text.as_str())?).err();
    assert!(matches!(error, Some(CanonicalFormError::Malformed(error)) if error.kind() == ParseErrorKind::TooLong));
    Ok(())
}
