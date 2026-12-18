//! Tags built from parts, and the parts refused.

use endonym::{
    build::{BuildError, ExtensionParts, TagParts},
    tag::{Grandfathered, LanguageTag, StructureError},
};

#[test]
fn a_language_and_a_region_make_a_tag() -> anyhow::Result<()> {
    let tag = TagParts::builder().language("en".parse()?).region("US".parse()?).build().to_tag()?;
    assert_eq!(tag.as_str(), "en-US");
    assert_eq!(tag.region(), Some("US".parse()?));
    Ok(())
}

/// RFC 5646 section 4.5 step 1 orders extensions by singleton.
#[test]
fn extensions_given_out_of_order_are_written_in_order() -> anyhow::Result<()> {
    let tag = TagParts::builder()
        .language("en".parse()?)
        .extensions([
            ExtensionParts::new("b".parse()?, ["bbb".parse()?]),
            ExtensionParts::new("a".parse()?, ["aaa".parse()?]),
        ])
        .build()
        .to_tag()?;
    assert_eq!(tag.as_str(), "en-a-aaa-b-bbb");
    Ok(())
}

/// A variant occurs at most once (RFC 5646 section 2.2.5 rule 5).
#[test]
fn a_repeated_variant_is_refused() -> anyhow::Result<()> {
    let parts = TagParts::builder()
        .language("de".parse()?)
        .variants(["1996".parse()?, "1901".parse()?, "1996".parse()?])
        .build();
    assert_eq!(
        parts.to_tag(),
        Err(BuildError::Structure(StructureError::DuplicateVariant {
            variant: "1996".parse()?,
            offset: 13
        }))
    );
    Ok(())
}

/// A singleton starts at most one extension (RFC 5646 section 2.2.6 rule 3).
#[test]
fn a_repeated_singleton_is_refused() -> anyhow::Result<()> {
    let parts = TagParts::builder()
        .language("ar".parse()?)
        .extensions([
            ExtensionParts::new("a".parse()?, ["aaa".parse()?]),
            ExtensionParts::new("b".parse()?, ["bbb".parse()?]),
            ExtensionParts::new("a".parse()?, ["ccc".parse()?]),
        ])
        .build();
    assert_eq!(
        parts.to_tag(),
        Err(BuildError::Structure(StructureError::DuplicateSingleton {
            singleton: "a".parse()?,
            offset: 9
        }))
    );
    Ok(())
}

/// Each singleton is followed by at least one extension subtag (RFC 5646 section 2.2.6 rule 6).
#[test]
fn an_extension_without_subtags_is_refused() -> anyhow::Result<()> {
    let parts = TagParts::builder()
        .language("en".parse()?)
        .extensions([ExtensionParts::new("a".parse()?, [])])
        .build();
    assert_eq!(parts.to_tag(), Err(BuildError::EmptyExtension("a".parse()?)));
    Ok(())
}

/// A regular grandfathered tag matches `langtag` too, and is read as the grandfathered tag (RFC 5646 section 2.2.8).
#[test]
fn parts_that_spell_a_regular_grandfathered_tag_make_that_tag() -> anyhow::Result<()> {
    let tag = TagParts::builder().language("zh".parse()?).variants(["guoyu".parse()?]).build().to_tag()?;
    assert_eq!(tag.as_grandfathered(), Some(Grandfathered::ZhGuoyu));
    assert_eq!(tag, LanguageTag::<&str>::try_from("zh-guoyu")?);
    Ok(())
}

#[test]
fn a_built_tag_equals_the_parse_of_its_text_in_canonical_case() -> anyhow::Result<()> {
    let tag = TagParts::builder()
        .language("ZH".parse()?)
        .extlang("Cmn".parse()?)
        .script("HANS".parse()?)
        .region("cn".parse()?)
        .build()
        .to_tag()?;
    assert_eq!(tag.as_str(), "zh-cmn-Hans-CN");
    assert_eq!(tag.as_str(), tag.canonical_case().to_string());
    assert_eq!(tag.as_normal().map(|normal| normal.extlangs().len()), Some(1));
    Ok(())
}
