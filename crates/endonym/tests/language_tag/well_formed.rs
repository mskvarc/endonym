//! Well-formed tags read through their typed components, most of them the examples of RFC 5646 Appendix A.

use crate::parts::{Parts, parts, texts};
use endonym::{
    subtag::{Language, Region, Script, Singleton},
    tag::{Grandfathered, GrandfatheredClass, LanguageTag, MAX_LENGTH, TagKind},
};

#[test]
fn simple_language_subtags_are_normal_tags_with_only_a_language() {
    for text in ["de", "fr", "ja"] {
        assert_eq!(
            parts(text),
            Parts {
                language: text.into(),
                ..Parts::default()
            }
        );
    }
}

#[test]
fn i_enochian_is_an_irregular_grandfathered_tag_without_components() -> anyhow::Result<()> {
    let tag = LanguageTag::parse("i-enochian")?;
    assert_eq!(tag.kind(), TagKind::Grandfathered(Grandfathered::IEnochian));
    assert_eq!(tag.as_grandfathered().map(Grandfathered::class), Some(GrandfatheredClass::Irregular));
    assert!(tag.as_normal().is_none());
    assert_eq!(tag.language(), None);
    Ok(())
}

#[test]
fn a_script_follows_the_language() -> anyhow::Result<()> {
    for (text, script) in [("zh-Hant", "Hant"), ("zh-Hans", "Hans"), ("sr-Cyrl", "Cyrl"), ("sr-Latn", "Latn")] {
        assert_eq!(LanguageTag::parse(text)?.script(), Some(script.parse()?), "{text}");
    }
    Ok(())
}

#[test]
fn an_extended_language_subtag_follows_a_two_letter_language() {
    assert_eq!(
        parts("zh-cmn-Hans-CN"),
        Parts {
            language: "zh".into(),
            extlangs: texts(["cmn"]),
            script: Some("Hans".into()),
            region: Some("CN".into()),
            ..Parts::default()
        }
    );
    assert_eq!(
        parts("zh-yue-HK"),
        Parts {
            language: "zh".into(),
            extlangs: texts(["yue"]),
            region: Some("HK".into()),
            ..Parts::default()
        }
    );
}

#[test]
fn the_primary_language_counterparts_have_no_extended_language_subtag() {
    assert_eq!(
        parts("cmn-Hans-CN"),
        Parts {
            language: "cmn".into(),
            script: Some("Hans".into()),
            region: Some("CN".into()),
            ..Parts::default()
        }
    );
    assert_eq!(
        parts("yue-HK"),
        Parts {
            language: "yue".into(),
            region: Some("HK".into()),
            ..Parts::default()
        }
    );
}

#[test]
fn a_script_and_a_region_follow_the_language() {
    for (text, language, script, region) in [("zh-Hans-CN", "zh", "Hans", "CN"), ("sr-Latn-RS", "sr", "Latn", "RS")] {
        assert_eq!(
            parts(text),
            Parts {
                language: language.into(),
                script: Some(script.into()),
                region: Some(region.into()),
                ..Parts::default()
            }
        );
    }
}

#[test]
fn variants_are_read_in_written_order() {
    assert_eq!(parts("sl-rozaj").variants, texts(["rozaj"]));
    assert_eq!(parts("sl-rozaj-biske").variants, texts(["rozaj", "biske"]));
    assert_eq!(parts("sl-nedis").variants, texts(["nedis"]));
}

#[test]
fn a_region_precedes_the_variants() {
    for (text, region, variant) in [("de-CH-1901", "CH", "1901"), ("sl-IT-nedis", "IT", "nedis")] {
        let parts = parts(text);
        assert_eq!((parts.region, parts.variants), (Some(region.into()), texts([variant])), "{text}");
    }
}

#[test]
fn a_script_a_region_and_a_variant_are_each_read_in_their_position() {
    assert_eq!(
        parts("hy-Latn-IT-arevela"),
        Parts {
            language: "hy".into(),
            script: Some("Latn".into()),
            region: Some("IT".into()),
            variants: texts(["arevela"]),
            ..Parts::default()
        }
    );
}

#[test]
fn a_region_is_two_letters_or_a_un_m49_code() -> anyhow::Result<()> {
    assert_eq!(LanguageTag::parse("de-DE")?.region(), Some("DE".parse()?));
    assert_eq!(LanguageTag::parse("en-US")?.region(), Some("US".parse()?));
    let region = LanguageTag::parse("es-419")?.region();
    assert_eq!(region, Some("419".parse()?));
    assert!(region.is_some_and(Region::is_un_m49));
    Ok(())
}

#[test]
fn private_use_subtags_are_read_in_lowercase_and_the_section_as_written() -> anyhow::Result<()> {
    assert_eq!(parts("de-CH-x-phonebk").private_use, texts(["phonebk"]));
    assert_eq!(parts("az-Arab-x-AZE-derbend").private_use, texts(["aze", "derbend"]));
    let tag = LanguageTag::parse("az-Arab-x-AZE-derbend")?;
    assert_eq!(tag.private_use().map(|private_use| private_use.as_str()), Some("x-AZE-derbend"));
    Ok(())
}

#[test]
fn a_private_use_tag_has_only_its_private_use_section() -> anyhow::Result<()> {
    let tag = LanguageTag::parse("x-whatever")?;
    assert_eq!(tag.kind(), TagKind::PrivateUse);
    assert_eq!(tag.language(), None);
    let subtags: Vec<String> = tag
        .private_use()
        .into_iter()
        .flat_map(|private_use| private_use.subtags())
        .map(|subtag| subtag.to_string())
        .collect();
    assert_eq!(subtags, ["whatever"]);
    Ok(())
}

#[test]
fn private_use_ranges_of_language_script_and_region_are_recognised() -> anyhow::Result<()> {
    let tag = LanguageTag::parse("qaa-Qaaa-QM-x-southern")?;
    assert!(tag.language().is_some_and(Language::is_private_use));
    assert!(tag.script().is_some_and(Script::is_private_use));
    assert!(tag.region().is_some_and(Region::is_private_use));
    assert_eq!(parts("qaa-Qaaa-QM-x-southern").private_use, texts(["southern"]));
    for text in ["de-Qaaa", "sr-Latn-QM", "sr-Qaaa-RS"] {
        assert_eq!(LanguageTag::parse(text)?.kind(), TagKind::Normal, "{text}");
    }
    Ok(())
}

#[test]
fn an_extension_has_its_singleton_and_subtags() {
    assert_eq!(parts("en-US-u-islamcal").extensions, [("u".into(), texts(["islamcal"]))]);
}

#[test]
fn an_extension_precedes_private_use() {
    let parts = parts("zh-CN-a-myext-x-private");
    assert_eq!(
        (parts.extensions, parts.private_use),
        (vec![("a".into(), texts(["myext"]))], texts(["private"]))
    );
}

#[test]
fn extensions_are_read_in_written_order() {
    assert_eq!(
        parts("en-a-myext-b-another").extensions,
        [("a".into(), texts(["myext"])), ("b".into(), texts(["another"]))]
    );
}

#[test]
fn the_regular_grandfathered_tags_are_grandfathered_rather_than_normal() -> anyhow::Result<()> {
    for text in [
        "art-lojban",
        "cel-gaulish",
        "no-bok",
        "no-nyn",
        "zh-guoyu",
        "zh-hakka",
        "zh-min",
        "zh-min-nan",
        "zh-xiang",
    ] {
        let tag = LanguageTag::parse(text)?;
        assert_eq!(tag.as_grandfathered().map(Grandfathered::class), Some(GrandfatheredClass::Regular), "{text}");
        assert!(tag.as_normal().is_none(), "{text}");
    }
    Ok(())
}

#[test]
fn the_irregular_grandfathered_tags_are_grandfathered_in_any_case() -> anyhow::Result<()> {
    for text in [
        "en-GB-oed",
        "i-ami",
        "i-bnn",
        "i-default",
        "i-enochian",
        "i-hak",
        "i-klingon",
        "i-lux",
        "i-mingo",
        "i-navajo",
        "i-pwn",
        "i-tao",
        "i-tay",
        "i-tsu",
        "sgn-BE-FR",
        "sgn-BE-NL",
        "sgn-CH-DE",
        "I-AMI",
    ] {
        let tag = LanguageTag::parse(text)?;
        assert_eq!(tag.as_grandfathered().map(Grandfathered::class), Some(GrandfatheredClass::Irregular), "{text}");
        assert!(tag.private_use().is_none(), "{text}");
    }
    Ok(())
}

#[test]
fn every_accessor_and_iterator_returns_for_tags_that_end_early() -> anyhow::Result<()> {
    for text in ["en", "en-US", "de-Latn", "zh-Hant-TW"] {
        let tag = LanguageTag::parse(text)?;
        let normal = tag.as_normal().ok_or_else(|| anyhow::anyhow!("{text} is not normal"))?;
        let _: (Option<Script>, Option<Region>) = (tag.script(), tag.region());
        assert_eq!(normal.extlangs().count() + normal.variants().count() + normal.extensions().count(), 0, "{text}");
        assert!(tag.private_use().is_none() && normal.private_use().is_none(), "{text}");
        assert_eq!(tag.check_structure(), Ok(()), "{text}");
        assert_eq!(tag.canonical_case().to_string(), text, "{text}");
    }
    Ok(())
}

#[test]
fn extensions_are_not_private_use() -> anyhow::Result<()> {
    for text in ["en-a-bbb", "en-US-u-ca-gregory"] {
        assert!(LanguageTag::parse(text)?.private_use().is_none(), "{text}");
    }
    Ok(())
}

#[test]
fn an_extension_is_found_by_its_singleton_in_any_case() -> anyhow::Result<()> {
    let singleton: Singleton = "a".parse()?;
    assert_eq!(singleton, "A");
    let tag = LanguageTag::parse("en-A-bbb")?;
    let extension = tag.as_normal().and_then(|tag| tag.extension(singleton));
    assert_eq!(extension.map(|extension| extension.as_str()), Some("A-bbb"));
    Ok(())
}

#[test]
fn a_tag_keeps_its_case_while_its_values_take_theirs() -> anyhow::Result<()> {
    let tag: LanguageTag = "EN-latn-us".parse()?;
    assert_eq!(tag.as_str(), "EN-latn-us");
    assert_eq!(
        parts("EN-latn-us"),
        Parts {
            language: "en".into(),
            script: Some("Latn".into()),
            region: Some("US".into()),
            ..Parts::default()
        }
    );
    assert_eq!(tag, "en-Latn-US".parse::<LanguageTag>()?);
    Ok(())
}

#[test]
fn a_language_of_four_letters_is_reserved_and_of_eight_is_accepted() -> anyhow::Result<()> {
    assert!(LanguageTag::parse("root")?.language().is_some_and(Language::is_reserved));
    assert_eq!(parts("abcdefgh").language, "abcdefgh");
    Ok(())
}

#[test]
fn three_digits_are_a_region_and_four_or_five_a_variant() {
    assert_eq!(parts("de-123").region, Some("123".into()));
    assert_eq!(parts("de-1234").variants, texts(["1234"]));
    assert_eq!(parts("de-12345").variants, texts(["12345"]));
}

#[test]
fn three_extended_language_subtags_are_well_formed() {
    assert_eq!(parts("zh-abc-def-ghi").extlangs, texts(["abc", "def", "ghi"]));
}

#[test]
fn private_use_subtags_may_be_one_character() -> anyhow::Result<()> {
    assert_eq!(parts("en-x-a").private_use, texts(["a"]));
    let tag = LanguageTag::parse("x-a-b-c")?;
    assert_eq!(tag.kind(), TagKind::PrivateUse);
    let subtags: Vec<String> = tag
        .private_use()
        .into_iter()
        .flat_map(|private_use| private_use.subtags())
        .map(|subtag| subtag.to_string())
        .collect();
    assert_eq!(subtags, ["a", "b", "c"]);
    Ok(())
}

#[test]
fn a_tag_of_the_maximum_length_parses_and_reads() -> anyhow::Result<()> {
    let text = format!("x{}", "-a".repeat(MAX_LENGTH / 2));
    assert_eq!(text.len(), MAX_LENGTH);
    let tag: LanguageTag = text.parse()?;
    assert_eq!(tag.private_use().map(|private_use| private_use.subtags().len()), Some(MAX_LENGTH / 2));
    Ok(())
}
