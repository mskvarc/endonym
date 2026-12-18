//! The validity rules of RFC 5646 that need no registry, which forbid a repeated variant (section 2.2.5 rule 5), a repeated singleton (section 2.2.6 rule 3) and an extended language subtag in a reserved position (section 2.2.2 rule 4).

use crate::parts::{parts, texts};
use endonym::tag::{LanguageTag, StructureError, SubtagUniqueness};

#[test]
fn a_tag_without_defects_is_unique_and_passes() -> anyhow::Result<()> {
    let tag = LanguageTag::parse("en-US")?;
    assert_eq!(tag.uniqueness(), SubtagUniqueness::Unique);
    assert_eq!(tag.check_structure(), Ok(()));
    Ok(())
}

#[test]
fn a_repeated_variant_parses_and_fails_the_check() -> anyhow::Result<()> {
    let tag = LanguageTag::parse("de-1996-1996")?;
    assert_eq!(tag.uniqueness(), SubtagUniqueness::Duplicated);
    assert_eq!(
        tag.check_structure(),
        Err(StructureError::DuplicateVariant {
            variant: "1996".parse()?,
            offset: 8
        })
    );
    Ok(())
}

#[test]
fn a_repeated_singleton_parses_fails_the_check_and_finds_its_first_extension() -> anyhow::Result<()> {
    let tag = LanguageTag::parse("ar-a-aaa-b-bbb-a-ccc")?;
    assert_eq!(tag.uniqueness(), SubtagUniqueness::Duplicated);
    assert_eq!(
        tag.check_structure(),
        Err(StructureError::DuplicateSingleton {
            singleton: "a".parse()?,
            offset: 15
        })
    );
    let extension = tag.as_normal().and_then(|tag| tag.extension("a".parse().ok()?));
    assert_eq!(
        extension.map(|extension| extension.subtags().map(|subtag| subtag.to_string()).collect::<Vec<_>>()),
        Some(texts(["aaa"]))
    );
    Ok(())
}

#[test]
fn an_extended_language_subtag_past_the_first_is_in_a_reserved_position() -> anyhow::Result<()> {
    for (text, reserved) in [("zh-abc-def-ghi", "def"), ("zh-cmn-yue", "yue")] {
        let tag = LanguageTag::parse(text)?;
        assert_eq!(tag.uniqueness(), SubtagUniqueness::Unique, "{text}");
        assert_eq!(
            tag.check_structure(),
            Err(StructureError::ReservedExtlang {
                extlang: reserved.parse()?,
                offset: 7
            }),
            "{text}"
        );
    }
    assert_eq!(parts("zh-cmn-yue").extlangs, texts(["cmn", "yue"]));
    Ok(())
}
