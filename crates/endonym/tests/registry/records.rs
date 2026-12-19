//! The dates, scope and text of RFC 5646 section 3.1, as the accessors of the bundled registry's records give them.

use endonym::registry::{BundledRegistry, Date, LanguageRecord, Scope, SubtagRegistry};

/// The year, month and day of `date`.
const fn ymd(date: Date) -> (u16, u8, u8) {
    (date.year(), date.month(), date.day())
}

/// 'und' is special, 'gem' a collection, and a language without a Scope field an individual language (RFC 5646 section 3.1.11).
#[test]
fn each_language_record_has_its_scope() -> anyhow::Result<()> {
    let scope = |subtag: &str| -> anyhow::Result<Option<Scope>> { Ok(BundledRegistry.language(subtag.parse()?).map(LanguageRecord::scope)) };
    assert_eq!(scope("und")?, Some(Scope::Special));
    assert_eq!(scope("gem")?, Some(Scope::Collection));
    assert_eq!(scope("nan")?, Some(Scope::Individual));
    assert_eq!(scope("zh")?, Some(Scope::Macrolanguage));
    assert_eq!(
        BundledRegistry.language("nan".parse()?).and_then(LanguageRecord::macrolanguage),
        Some("zh".parse()?)
    );
    Ok(())
}

/// Every record has the date it was added, and a deprecated one the date of that too (RFC 5646 sections 3.1.2 and 3.1.6).
#[test]
fn a_record_gives_the_dates_it_was_added_and_deprecated() -> anyhow::Result<()> {
    let region = BundledRegistry
        .region("YD".parse()?)
        .ok_or_else(|| anyhow::anyhow!("YD is a registered region"))?;
    assert_eq!((ymd(region.added()), region.deprecated().map(ymd)), ((2005, 10, 16), Some((1990, 8, 14))));
    let script = BundledRegistry
        .script("Latn".parse()?)
        .ok_or_else(|| anyhow::anyhow!("Latn is a registered script"))?;
    assert_eq!((ymd(script.added()), script.deprecated().map(ymd)), ((2005, 10, 16), None));
    assert_eq!(ymd(BundledRegistry.file_date()), (2026, 11, 30));
    Ok(())
}

/// A record may hold several descriptions and comments, in registry order (RFC 5646 sections 3.1.5 and 3.1.12).
#[cfg(feature = "registry-descriptions")]
#[test]
fn the_descriptions_and_comments_of_a_record_read_in_registry_order_from_either_end() -> anyhow::Result<()> {
    let record = BundledRegistry
        .language("nan".parse()?)
        .ok_or_else(|| anyhow::anyhow!("nan is a registered language"))?;
    assert!(record.descriptions().eq(["Min Nan Chinese", "Taigi", "Taiwanese"]));
    assert!(record.descriptions().rev().eq(["Taiwanese", "Taigi", "Min Nan Chinese"]));
    assert_eq!(record.comments().count(), 0);
    let whole_tag = BundledRegistry
        .whole_tags()
        .iter()
        .find(|record| record.tag() == "zh-min")
        .ok_or_else(|| anyhow::anyhow!("zh-min is a grandfathered tag"))?;
    assert!(whole_tag.comments().eq(["see cdo, cpx, czo, mnp, nan"]));
    Ok(())
}
