//! Lookup (RFC 4647 section 3.4) and its fallback, with the default left to the caller (section 3.4.1).

use crate::priority_list::{ranges, tags};
use endonym::range::{BasicRange, LookupTrim, lookup};

/// The text of the tag lookup finds for `priority_list` among `available`.
fn found(priority_list: &[&str], available: &[&str], trim: LookupTrim) -> anyhow::Result<Option<String>> {
    let available = tags(available)?;
    Ok(lookup(&ranges(priority_list)?, &available, trim).map(ToString::to_string))
}

/// The fallback pattern of "zh-Hant-CN-x-private1-private2" in RFC 4647 section 3.4.
#[test]
fn the_fallback_drops_a_singleton_with_the_subtag_after_it() -> anyhow::Result<()> {
    let range = BasicRange::parse("zh-Hant-CN-x-private1-private2")?;
    let candidates: Vec<&str> = range.lookup_candidates(LookupTrim::KeepAll).map(BasicRange::into_inner).collect();
    assert_eq!(
        candidates,
        ["zh-Hant-CN-x-private1-private2", "zh-Hant-CN-x-private1", "zh-Hant-CN", "zh-Hant", "zh"]
    );
    Ok(())
}

/// "de-ch" finds "de" or "de-CH", never "de-CH-1996" (RFC 4647 section 3.4).
#[test]
fn lookup_never_finds_a_tag_more_specific_than_the_range() -> anyhow::Result<()> {
    assert_eq!(found(&["de-ch"], &["de-CH-1996", "de"], LookupTrim::KeepAll)?.as_deref(), Some("de"));
    assert_eq!(
        found(&["de-ch"], &["de-CH-1996", "de-CH", "de"], LookupTrim::KeepAll)?.as_deref(),
        Some("de-CH")
    );
    assert_eq!(found(&["de-ch"], &["de-CH-1996"], LookupTrim::KeepAll)?, None);
    Ok(())
}

/// "*" alone leaves the default to compute, and followed by other ranges it is skipped (RFC 4647 section 3.4).
#[test]
fn the_wildcard_is_skipped() -> anyhow::Result<()> {
    assert_eq!(found(&["*"], &["fr"], LookupTrim::KeepAll)?, None);
    assert_eq!(found(&["*", "fr"], &["fr"], LookupTrim::KeepAll)?.as_deref(), Some("fr"));
    assert_eq!(found(&["de", "*"], &["fr"], LookupTrim::KeepAll)?, None);
    Ok(())
}

/// "fr-FR, zh-Hant" with the default range "ja-JP" appended searches fr-FR, fr, zh-Hant, zh, ja-JP, ja (RFC 4647 section 3.4.1).
#[test]
fn a_default_range_is_searched_after_the_whole_priority_list() -> anyhow::Result<()> {
    let priority_list = ranges(&["fr-FR", "zh-Hant", "ja-JP"])?;
    let searched: Vec<&str> = priority_list
        .iter()
        .flat_map(|range| range.lookup_candidates(LookupTrim::KeepAll))
        .map(BasicRange::into_inner)
        .collect();
    assert_eq!(searched, ["fr-FR", "fr", "zh-Hant", "zh", "ja-JP", "ja"]);
    assert_eq!(
        found(&["fr-FR", "zh-Hant", "ja-JP"], &["ja", "zh"], LookupTrim::KeepAll)?.as_deref(),
        Some("zh")
    );
    assert_eq!(found(&["fr-FR", "zh-Hant", "ja-JP"], &["ja"], LookupTrim::KeepAll)?.as_deref(), Some("ja"));
    Ok(())
}

/// The range "de-Latn-DE" finds "de" rather than "de-DE" (RFC 4647 section 4.1).
#[test]
fn an_unneeded_subtag_skips_a_better_tag() -> anyhow::Result<()> {
    assert_eq!(found(&["de-Latn-DE"], &["de-DE", "de"], LookupTrim::KeepAll)?.as_deref(), Some("de"));
    Ok(())
}

#[test]
fn every_range_is_tried_before_the_next_one() -> anyhow::Result<()> {
    assert_eq!(found(&["fr-CH", "de"], &["de", "fr"], LookupTrim::KeepAll)?.as_deref(), Some("fr"));
    assert_eq!(found(&["FR-ch"], &["Fr"], LookupTrim::KeepAll)?.as_deref(), Some("Fr"));
    Ok(())
}

/// RFC 4647 section 3.4 allows removing extensions and private use from the range and from the tags compared.
#[test]
fn dropping_extensions_and_private_use_compares_ranges_and_tags_without_them() -> anyhow::Result<()> {
    let priority_list = ["de-CH-u-co-phonebk"];
    let available = ["de-CH-x-region", "de"];
    assert_eq!(found(&priority_list, &available, LookupTrim::KeepAll)?.as_deref(), Some("de"));
    assert_eq!(
        found(&priority_list, &available, LookupTrim::DropExtensionsAndPrivateUse)?.as_deref(),
        Some("de-CH-x-region")
    );
    assert_eq!(
        found(&["x-whatever"], &["x-whatever"], LookupTrim::DropExtensionsAndPrivateUse)?.as_deref(),
        Some("x-whatever")
    );
    assert_eq!(found(&["x-whatever"], &["x-other"], LookupTrim::DropExtensionsAndPrivateUse)?, None);
    Ok(())
}
