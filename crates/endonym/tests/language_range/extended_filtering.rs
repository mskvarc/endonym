//! Extended filtering (RFC 4647 section 3.3.2).

use endonym::{
    range::{ExtendedRange, filter_extended},
    tag::LanguageTag,
};

/// Whether the extended range `range` matches the tag `tag`; an error when either is refused.
fn matches(range: &str, tag: &str) -> anyhow::Result<bool> {
    Ok(ExtendedRange::<&str>::try_from(range)?.matches(&LanguageTag::<&str>::try_from(tag)?))
}

/// The tags that "de-*-DE" matches in RFC 4647 section 3.3.2.
#[test]
fn de_star_de_matches_the_tags_of_rfc_4647() -> anyhow::Result<()> {
    for tag in ["de-DE", "de-de", "de-Latn-DE", "de-Latf-DE", "de-DE-x-goethe", "de-Latn-DE-1996", "de-Deva-DE"] {
        assert!(matches("de-*-DE", tag)?, "{tag}");
    }
    Ok(())
}

/// "de" misses 'DE', "de-x-DE" holds the singleton 'x' before 'DE', and in "de-Deva" 'Deva' is not 'DE' (RFC 4647 section 3.3.2).
#[test]
fn de_star_de_refuses_the_tags_of_rfc_4647() -> anyhow::Result<()> {
    for tag in ["de", "de-x-DE", "de-Deva"] {
        assert!(!matches("de-*-DE", tag)?, "{tag}");
    }
    Ok(())
}

/// "de-DE" is a synonym of "de-*-DE" (RFC 4647 section 3.3.2).
#[test]
fn a_range_without_a_wildcard_skips_intervening_subtags_too() -> anyhow::Result<()> {
    for tag in ["de-DE", "de-Latn-DE", "de-DE-x-goethe"] {
        assert!(matches("de-DE", tag)?, "{tag}");
    }
    assert!(!matches("de-DE", "de-x-DE")?);
    Ok(())
}

#[test]
fn a_wildcard_first_matches_any_first_subtag() -> anyhow::Result<()> {
    assert!(matches("*-GB", "en-GB")?);
    assert!(!matches("*-GB", "en-US")?);
    assert!(matches("*-CH", "fr-CH")?);
    Ok(())
}

#[test]
fn a_wildcard_last_matches_the_tag_without_more_subtags() -> anyhow::Result<()> {
    assert!(matches("en-*", "en")?);
    assert!(matches("en-*", "en-GB")?);
    assert!(!matches("en-*", "fr")?);
    Ok(())
}

#[test]
fn filtering_returns_matches_in_priority_order_then_input_order() -> anyhow::Result<()> {
    let priority_list: Vec<ExtendedRange> = vec!["*-CH".parse()?, "de-*-DE".parse()?];
    let tags: Vec<LanguageTag> = vec!["de-Latn-DE".parse()?, "it-CH".parse()?, "de-CH".parse()?, "en".parse()?];
    let found: Vec<&str> = filter_extended(&priority_list, &tags).map(LanguageTag::as_str).collect();
    assert_eq!(found, ["it-CH", "de-CH", "de-Latn-DE"]);
    Ok(())
}

/// A first subtag of `*` matches any first subtag (RFC 4647 section 3.3.2 step 1), so the range `*` alone matches every tag, of every kind.
#[test]
fn a_lone_wildcard_matches_a_tag_of_every_kind() -> anyhow::Result<()> {
    for tag in ["de", "zh-Hant-TW", "x-whatever", "i-klingon", "zh-min-nan", "en-a-bbb-x-a"] {
        assert!(matches("*", tag)?, "{tag}");
    }
    Ok(())
}
