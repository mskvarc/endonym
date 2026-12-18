//! Basic filtering (RFC 4647 section 3.3.1) and the order of filtered results (section 3.3).

use crate::priority_list::{ranges, tags};
use endonym::{
    range::{BasicRange, filter_basic},
    tag::LanguageTag,
};

/// Whether the basic range `range` matches the tag `tag`; an error when either is refused.
fn matches(range: &str, tag: &str) -> anyhow::Result<bool> {
    Ok(BasicRange::<&str>::try_from(range)?.matches(&LanguageTag::<&str>::try_from(tag)?))
}

/// "de-de" matches "de-DE-1996", but not "de-Deva" or "de-Latn-DE" (RFC 4647 section 3.3.1).
#[test]
fn de_de_matches_the_tags_it_is_a_prefix_of_and_no_other() -> anyhow::Result<()> {
    assert!(matches("de-de", "de-DE-1996")?);
    assert!(matches("de-de", "de-DE")?);
    assert!(!matches("de-de", "de-Deva")?);
    assert!(!matches("de-de", "de-Latn-DE")?);
    Ok(())
}

#[test]
fn a_prefix_must_end_where_a_subtag_ends() -> anyhow::Result<()> {
    assert!(matches("de", "de")?);
    assert!(matches("de", "de-CH")?);
    assert!(!matches("de", "deu")?);
    Ok(())
}

/// "de-CH" sees "de-CH-1996" but never "de" (RFC 4647 section 3.3).
#[test]
fn a_range_never_matches_a_tag_with_fewer_subtags() -> anyhow::Result<()> {
    assert!(matches("de-CH", "de-CH-1996")?);
    assert!(!matches("de-CH", "de")?);
    Ok(())
}

/// The range "*" matches any tag (RFC 4647 section 3.3.1).
#[test]
fn the_wildcard_matches_every_tag() -> anyhow::Result<()> {
    for tag in ["de", "en-GB-oed", "x-whatever", "zh-Hant-CN-u-co-pinyin"] {
        assert!(matches("*", tag)?, "{tag}");
    }
    Ok(())
}

/// Filtering returns results in descending level of preference (RFC 4647 section 3.3), here each range's matches in input order.
#[test]
fn filtering_returns_matches_in_priority_order_then_input_order() -> anyhow::Result<()> {
    let tags = tags(&["de-AT", "fr-CA", "de"])?;
    let found: Vec<&str> = filter_basic(&ranges(&["fr", "de"])?, &tags).map(LanguageTag::as_str).collect();
    assert_eq!(found, ["fr-CA", "de-AT", "de"]);
    Ok(())
}

#[test]
fn a_tag_two_ranges_match_is_returned_once() -> anyhow::Result<()> {
    let tags = tags(&["de-AT", "en", "de"])?;
    let found: Vec<&str> = filter_basic(&ranges(&["de", "de-AT", "*"])?, &tags).map(LanguageTag::as_str).collect();
    assert_eq!(found, ["de-AT", "de", "en"]);
    Ok(())
}
