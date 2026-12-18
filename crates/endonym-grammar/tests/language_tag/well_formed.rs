//! Well-formed tags, most of them the examples of RFC 5646 Appendix A, and the components their layouts locate.

use crate::components::{Components, components};
use endonym_grammar::{
    range::{parse_basic_range, parse_extended_range},
    tag::{Grandfathered, GrandfatheredClass, MAX_LENGTH, TagKind, parse_language_tag},
};

#[test]
fn simple_language_subtags_are_normal_tags_with_only_a_language() {
    for text in ["de", "fr", "ja"] {
        assert_eq!(
            components(text),
            Components {
                language: text,
                ..Components::default()
            }
        );
    }
}

#[test]
fn i_enochian_is_an_irregular_grandfathered_tag() -> anyhow::Result<()> {
    let kind = parse_language_tag("i-enochian")?.kind();
    assert_eq!(kind, TagKind::Grandfathered(Grandfathered::IEnochian));
    assert_eq!(Grandfathered::IEnochian.class(), GrandfatheredClass::Irregular);
    Ok(())
}

#[test]
fn a_script_follows_the_language() {
    for (text, script) in [("zh-Hant", "-Hant"), ("zh-Hans", "-Hans"), ("sr-Cyrl", "-Cyrl"), ("sr-Latn", "-Latn")] {
        assert_eq!(components(text).script, script, "{text}");
    }
}

#[test]
fn an_extended_language_subtag_follows_a_two_letter_language() {
    assert_eq!(
        components("zh-cmn-Hans-CN"),
        Components {
            language: "zh",
            extlangs: "-cmn",
            script: "-Hans",
            region: "-CN",
            ..Components::default()
        }
    );
    assert_eq!(
        components("zh-yue-HK"),
        Components {
            language: "zh",
            extlangs: "-yue",
            region: "-HK",
            ..Components::default()
        }
    );
}

#[test]
fn the_primary_language_counterparts_have_no_extended_language_subtag() {
    assert_eq!(
        components("cmn-Hans-CN"),
        Components {
            language: "cmn",
            script: "-Hans",
            region: "-CN",
            ..Components::default()
        }
    );
    assert_eq!(
        components("yue-HK"),
        Components {
            language: "yue",
            region: "-HK",
            ..Components::default()
        }
    );
}

#[test]
fn a_script_and_a_region_follow_the_language() {
    for (text, script, region) in [("zh-Hans-CN", "-Hans", "-CN"), ("sr-Latn-RS", "-Latn", "-RS")] {
        let parts = components(text);
        assert_eq!((parts.script, parts.region), (script, region), "{text}");
    }
}

#[test]
fn variants_follow_the_language() {
    for (text, variants) in [("sl-rozaj", "-rozaj"), ("sl-rozaj-biske", "-rozaj-biske"), ("sl-nedis", "-nedis")] {
        assert_eq!(
            components(text),
            Components {
                language: "sl",
                variants,
                ..Components::default()
            }
        );
    }
}

#[test]
fn variants_follow_a_region() {
    assert_eq!(
        components("de-CH-1901"),
        Components {
            language: "de",
            region: "-CH",
            variants: "-1901",
            ..Components::default()
        }
    );
    assert_eq!(
        components("sl-IT-nedis"),
        Components {
            language: "sl",
            region: "-IT",
            variants: "-nedis",
            ..Components::default()
        }
    );
}

#[test]
fn a_variant_follows_a_script_and_a_region() {
    assert_eq!(
        components("hy-Latn-IT-arevela"),
        Components {
            language: "hy",
            script: "-Latn",
            region: "-IT",
            variants: "-arevela",
            ..Components::default()
        }
    );
}

#[test]
fn a_region_is_two_letters_or_three_digits() {
    for (text, region) in [("de-DE", "-DE"), ("en-US", "-US"), ("es-419", "-419")] {
        assert_eq!(components(text).region, region, "{text}");
    }
}

#[test]
fn private_use_ends_a_normal_tag() {
    assert_eq!(
        components("de-CH-x-phonebk"),
        Components {
            language: "de",
            region: "-CH",
            private_use: "-x-phonebk",
            ..Components::default()
        }
    );
    assert_eq!(
        components("az-Arab-x-AZE-derbend"),
        Components {
            language: "az",
            script: "-Arab",
            private_use: "-x-AZE-derbend",
            ..Components::default()
        }
    );
}

#[test]
fn a_tag_of_private_use_alone_is_a_private_use_tag() -> anyhow::Result<()> {
    let layout = parse_language_tag("x-whatever")?;
    assert_eq!(layout.kind(), TagKind::PrivateUse);
    assert_eq!(layout.language(), 0..0);
    assert_eq!(layout.extensions(), 0..0);
    Ok(())
}

#[test]
fn private_use_ranges_of_the_registry_are_well_formed() {
    assert_eq!(
        components("qaa-Qaaa-QM-x-southern"),
        Components {
            language: "qaa",
            script: "-Qaaa",
            region: "-QM",
            private_use: "-x-southern",
            ..Components::default()
        }
    );
    for text in ["de-Qaaa", "sr-Latn-QM", "sr-Qaaa-RS"] {
        assert!(parse_language_tag(text).is_ok(), "{text}");
    }
}

#[test]
fn extensions_keep_their_written_order_before_private_use() {
    let cases = [
        ("en-US-u-islamcal", "-u-islamcal", ""),
        ("zh-CN-a-myext-x-private", "-a-myext", "-x-private"),
        ("en-a-myext-b-another", "-a-myext-b-another", ""),
        ("en-b-ccc-bbb-a-aaa-X-xyz", "-b-ccc-bbb-a-aaa", "-X-xyz"),
    ];
    for (text, extensions, private_use) in cases {
        let parts = components(text);
        assert_eq!((parts.extensions, parts.private_use), (extensions, private_use), "{text}");
    }
}

#[test]
fn the_nine_regular_grandfathered_tags_are_grandfathered_rather_than_normal() -> anyhow::Result<()> {
    let tags = [
        ("art-lojban", Grandfathered::ArtLojban),
        ("cel-gaulish", Grandfathered::CelGaulish),
        ("no-bok", Grandfathered::NoBok),
        ("no-nyn", Grandfathered::NoNyn),
        ("zh-guoyu", Grandfathered::ZhGuoyu),
        ("zh-hakka", Grandfathered::ZhHakka),
        ("zh-min", Grandfathered::ZhMin),
        ("zh-min-nan", Grandfathered::ZhMinNan),
        ("zh-xiang", Grandfathered::ZhXiang),
    ];
    for (text, tag) in tags {
        assert_eq!(parse_language_tag(text)?.kind(), TagKind::Grandfathered(tag), "{text}");
        assert_eq!(tag.class(), GrandfatheredClass::Regular, "{text}");
    }
    Ok(())
}

#[test]
fn the_seventeen_irregular_grandfathered_tags_parse_in_any_case() -> anyhow::Result<()> {
    let tags = [
        ("en-GB-oed", Grandfathered::EnGbOed),
        ("I-AMI", Grandfathered::IAmi),
        ("i-bnn", Grandfathered::IBnn),
        ("i-default", Grandfathered::IDefault),
        ("i-enochian", Grandfathered::IEnochian),
        ("i-hak", Grandfathered::IHak),
        ("i-klingon", Grandfathered::IKlingon),
        ("i-lux", Grandfathered::ILux),
        ("i-mingo", Grandfathered::IMingo),
        ("i-navajo", Grandfathered::INavajo),
        ("i-pwn", Grandfathered::IPwn),
        ("i-tao", Grandfathered::ITao),
        ("i-tay", Grandfathered::ITay),
        ("i-tsu", Grandfathered::ITsu),
        ("sgn-BE-FR", Grandfathered::SgnBeFr),
        ("SGN-be-nl", Grandfathered::SgnBeNl),
        ("sgn-CH-DE", Grandfathered::SgnChDe),
    ];
    for (text, tag) in tags {
        assert_eq!(parse_language_tag(text)?.kind(), TagKind::Grandfathered(tag), "{text}");
        assert_eq!(tag.class(), GrandfatheredClass::Irregular, "{text}");
    }
    Ok(())
}

#[test]
fn absent_components_are_empty_ranges_where_they_would_start() -> anyhow::Result<()> {
    let en = parse_language_tag("en")?;
    assert_eq!(
        [en.extlangs(), en.script(), en.region(), en.variants(), en.extensions()],
        [2..2, 2..2, 2..2, 2..2, 2..2]
    );
    let de_latn = parse_language_tag("de-Latn")?;
    assert_eq!([de_latn.region(), de_latn.variants(), de_latn.extensions()], [7..7, 7..7, 7..7]);
    Ok(())
}

#[test]
fn a_tag_with_extensions_and_no_private_use_has_an_empty_private_use_section() {
    for text in ["en-a-bbb", "en-US-u-ca-gregory"] {
        assert_eq!(components(text).private_use, "", "{text}");
    }
}

#[test]
fn a_singleton_in_upper_case_starts_an_extension() {
    assert_eq!(components("en-A-bbb").extensions, "-A-bbb");
}

#[test]
fn components_keep_the_case_they_were_written_in() {
    assert_eq!(
        components("EN-latn-us"),
        Components {
            language: "EN",
            script: "-latn",
            region: "-us",
            ..Components::default()
        }
    );
}

#[test]
fn a_language_of_four_to_eight_letters_is_well_formed() {
    assert_eq!(components("root").language, "root");
    assert_eq!(components("abcdefgh").language, "abcdefgh");
}

#[test]
fn three_digits_are_a_region_and_four_or_five_are_a_variant() {
    assert_eq!(components("de-123").region, "-123");
    assert_eq!(components("de-1234").variants, "-1234");
    assert_eq!(components("de-12345").variants, "-12345");
}

#[test]
fn the_reserved_second_and_third_extended_language_subtags_are_well_formed() {
    assert_eq!(components("zh-abc-def-ghi").extlangs, "-abc-def-ghi");
}

#[test]
fn private_use_subtags_may_be_one_character_long() -> anyhow::Result<()> {
    assert_eq!(components("en-x-a").private_use, "-x-a");
    assert_eq!(parse_language_tag("x-a-b-c")?.kind(), TagKind::PrivateUse);
    Ok(())
}

#[test]
fn a_tag_of_the_maximum_length_parses() -> anyhow::Result<()> {
    let mut text = String::from("x");
    while text.len() + 9 <= MAX_LENGTH {
        text.push_str("-abcdefgh");
    }
    text.push('-');
    text.push_str(&"a".repeat(MAX_LENGTH - text.len()));
    assert_eq!(text.len(), MAX_LENGTH);
    assert_eq!(parse_language_tag(&text)?.kind(), TagKind::PrivateUse);
    Ok(())
}

/// A tag up to the documented length limit is read whole, its last component ending at the last byte a layout addresses (RFC 5646 section 4.4.1).
#[test]
fn a_normal_tag_of_the_longest_length_ends_its_extensions_at_the_last_byte() -> anyhow::Result<()> {
    let text = format!("en-a{}-bb", "-abcdefg".repeat(8191));
    assert_eq!(text.len(), MAX_LENGTH);
    let layout = parse_language_tag(&text)?;
    assert_eq!(layout.kind(), TagKind::Normal);
    assert_eq!(layout.extensions(), 2..MAX_LENGTH);
    Ok(())
}

#[test]
fn every_grandfathered_tag_is_a_basic_and_an_extended_range() -> anyhow::Result<()> {
    for tag in Grandfathered::ALL {
        parse_basic_range(tag.as_str())?;
        parse_extended_range(tag.as_str())?;
    }
    Ok(())
}
