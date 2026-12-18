//! The bundled registry of `endonym` against the registry file it was generated from, both read with `registry-descriptions`.

use endonym::{
    registry::{BundledRegistry, LanguageRecord, OwnedRegistry, Scope, SubtagRegistry, VariantRecord},
    tag::{LanguageTag, TagKey},
};
use endonym_registry_generator::REGISTRY;
use jiff::civil::Date;

#[test]
fn the_file_date_is_2026_11_30() -> anyhow::Result<()> {
    assert_eq!(BundledRegistry.file_date(), Date::new(2026, 11, 30)?);
    Ok(())
}

#[test]
fn each_type_holds_the_records_of_the_registry_file() {
    let registry = BundledRegistry;
    assert_eq!(
        [
            registry.languages().len(),
            registry.extlangs().len(),
            registry.scripts().len(),
            registry.regions().len(),
            registry.variants().len(),
            registry.whole_tags().len(),
        ],
        [8278, 259, 225, 305, 141, 93]
    );
}

/// RFC 5646 section 3.1.1 writes the record-jar format with CRLF line ends; the file IANA publishes uses LF, and both read alike.
#[test]
fn the_registry_with_crlf_line_ends_loads_as_with_lf() -> anyhow::Result<()> {
    let with_lf = OwnedRegistry::from_text(REGISTRY)?;
    let with_crlf = OwnedRegistry::from_text(&REGISTRY.replace('\n', "\r\n"))?;
    assert_eq!(with_crlf.file_date(), with_lf.file_date());
    assert_eq!(with_crlf.languages(), with_lf.languages());
    assert_eq!(with_crlf.extlangs(), with_lf.extlangs());
    assert_eq!(with_crlf.scripts(), with_lf.scripts());
    assert_eq!(with_crlf.regions(), with_lf.regions());
    assert_eq!(with_crlf.variants(), with_lf.variants());
    assert_eq!(with_crlf.whole_tags(), with_lf.whole_tags());
    Ok(())
}

#[test]
fn the_registry_loaded_from_its_file_equals_the_bundled_one() -> anyhow::Result<()> {
    let owned = OwnedRegistry::from_text(REGISTRY)?;
    let bundled = BundledRegistry;
    assert_eq!(owned.file_date(), bundled.file_date());
    assert_eq!(owned.languages(), bundled.languages());
    assert_eq!(owned.extlangs(), bundled.extlangs());
    assert_eq!(owned.scripts(), bundled.scripts());
    assert_eq!(owned.regions(), bundled.regions());
    assert_eq!(owned.variants(), bundled.variants());
    assert_eq!(owned.whole_tags(), bundled.whole_tags());
    Ok(())
}

#[test]
fn every_registered_subtag_and_tag_is_found_alike_in_both_registries() -> anyhow::Result<()> {
    let owned = OwnedRegistry::from_text(REGISTRY)?;
    let bundled = BundledRegistry;
    for record in bundled.languages() {
        for subtag in [record.subtags().first(), record.subtags().last()] {
            assert_eq!(bundled.language(subtag), Some(record));
            assert_eq!(owned.language(subtag), Some(record));
        }
    }
    for record in bundled.extlangs() {
        assert_eq!(owned.extlang(record.subtags().first()), bundled.extlang(record.subtags().first()));
    }
    for record in bundled.scripts() {
        assert_eq!(owned.script(record.subtags().last()), Some(record));
        assert_eq!(bundled.script(record.subtags().last()), Some(record));
    }
    for record in bundled.regions() {
        assert_eq!(owned.region(record.subtags().last()), Some(record));
        assert_eq!(bundled.region(record.subtags().last()), Some(record));
    }
    for record in bundled.variants() {
        assert_eq!(owned.variant(record.subtags().first()), Some(record));
        assert_eq!(bundled.variant(record.subtags().first()), Some(record));
    }
    for record in bundled.whole_tags() {
        let key = record.tag().as_str().to_ascii_uppercase();
        assert_eq!(owned.whole_tag(TagKey::new(&key)), Some(record));
        assert_eq!(bundled.whole_tag(TagKey::new(&key)), Some(record));
    }
    Ok(())
}

/// A range stands for every subtag of its length between its ends (RFC 5646 section 3.1.1).
#[test]
fn a_subtag_inside_a_range_finds_the_range_record() -> anyhow::Result<()> {
    let registry = BundledRegistry;
    assert_eq!(registry.language("qmz".parse()?).map(LanguageRecord::scope), Some(Scope::PrivateUse));
    assert!(registry.script("Qabn".parse()?).is_some());
    assert!(registry.region("QS".parse()?).is_some());
    assert!(registry.region("XK".parse()?).is_some());
    assert!(registry.language("qa".parse()?).is_none());
    assert!(registry.script("Qaby".parse()?).is_none());
    Ok(())
}

#[test]
fn a_record_answers_with_its_fields() -> anyhow::Result<()> {
    let registry = BundledRegistry;
    let norwegian = registry.language("nb".parse()?);
    assert_eq!(norwegian.and_then(LanguageRecord::macrolanguage), Some("no".parse()?));
    assert_eq!(norwegian.and_then(LanguageRecord::suppress_script), Some("Latn".parse()?));
    assert_eq!(registry.language("zh".parse()?).map(LanguageRecord::scope), Some(Scope::Macrolanguage));
    let heploc = registry.variant("heploc".parse()?);
    assert_eq!(heploc.and_then(VariantRecord::preferred_value), Some("alalc97".parse()?));
    assert_eq!(heploc.and_then(VariantRecord::deprecated), Some(Date::new(2010, 2, 7)?));
    let oed = registry.whole_tag(TagKey::new("en-GB-oed"));
    assert_eq!(oed.and_then(|record| record.preferred_value()).map(LanguageTag::as_str), Some("en-GB-oxendict"));
    Ok(())
}

/// A folded line continues the body before it, and the fold reads as one space (RFC 5646 section 3.1.1).
#[test]
fn the_folded_ia_description_and_the_nb_description_read_as_written() -> anyhow::Result<()> {
    let owned = OwnedRegistry::from_text(REGISTRY)?;
    for registry in [&owned as &dyn SubtagRegistry, &BundledRegistry] {
        let interlingua: Vec<&str> = registry
            .language("ia".parse()?)
            .ok_or_else(|| anyhow::anyhow!("ia is a registered language"))?
            .descriptions()
            .collect();
        assert_eq!(
            interlingua,
            ["Interlingua (IALA)", "Interlingua (International Auxiliary Language Association)"]
        );
        let bokmal: Vec<&str> = registry
            .language("nb".parse()?)
            .ok_or_else(|| anyhow::anyhow!("nb is a registered language"))?
            .descriptions()
            .collect();
        assert_eq!(bokmal, ["Norwegian Bokmål"]);
        let vaidika = registry
            .variant("vaidika".parse()?)
            .ok_or_else(|| anyhow::anyhow!("vaidika is a registered variant"))?
            .comments()
            .count();
        assert_eq!(vaidika, 2);
    }
    Ok(())
}
