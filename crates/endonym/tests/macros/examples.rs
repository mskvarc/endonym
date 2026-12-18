//! The examples of RFC 5646 Appendix A and of RFC 4647, built by the macros, read as their parse in every accessor, and match as parsed tags and ranges do.

use endonym::{
    range::{BasicRange, ExtendedRange},
    tag::LanguageTag,
};

/// Each literal built by `$macro`, with its text.
macro_rules! built {
    ($macro:ident: $($text:literal),+ $(,)?) => {
        [$((endonym::$macro!($text), $text)),+]
    };
}

/// Every accessor of `tag` and of its normal view, written out, so that two tags read the same exactly when their texts and layouts give the same components.
fn reading(tag: &LanguageTag<&str>) -> String {
    let normal = tag.as_normal().map(|normal| {
        let extensions: Vec<_> = normal
            .extensions()
            .map(|extension| (extension.singleton(), extension.subtags().collect::<Vec<_>>(), extension.as_str()))
            .collect();
        format!(
            "{:?} {:?} {:?} {:?} {:?} {extensions:?} {:?} {:?} {:?}",
            normal.language(),
            normal.extlangs().collect::<Vec<_>>(),
            normal.script(),
            normal.region(),
            normal.variants().collect::<Vec<_>>(),
            normal.private_use().map(|private_use| private_use.subtags().collect::<Vec<_>>()),
            normal.unicode_extension().map(|unicode| unicode.map(|unicode| unicode.as_str())),
            normal
                .transformed_extension()
                .map(|transformed| transformed.map(|transformed| transformed.as_str())),
        )
    });
    format!(
        "{:?} {:?} {:?} {:?} {:?} {:?} {:?} {} {normal:?}",
        tag.kind(),
        tag.uniqueness(),
        tag.language(),
        tag.script(),
        tag.region(),
        tag.private_use().map(|private_use| private_use.as_str()),
        tag.check_structure(),
        tag.canonical_case(),
    )
}

#[test]
fn the_examples_of_rfc_5646_appendix_a_read_as_their_parse() -> anyhow::Result<()> {
    let examples = built![tag:
        "de", "fr", "ja", "i-enochian",
        "zh-Hant", "zh-Hans", "sr-Cyrl", "sr-Latn",
        "zh-cmn-Hans-CN", "cmn-Hans-CN", "zh-yue-HK", "yue-HK",
        "zh-Hans-CN", "sr-Latn-RS",
        "sl-rozaj", "sl-rozaj-biske", "sl-nedis",
        "de-CH-1901", "sl-IT-nedis",
        "hy-Latn-IT-arevela",
        "de-DE", "en-US", "es-419",
        "de-CH-x-phonebk", "az-Arab-x-AZE-derbend",
        "x-whatever", "qaa-Qaaa-QM-x-southern", "de-Qaaa", "sr-Latn-QM", "sr-Qaaa-RS",
        "en-US-u-islamcal", "zh-CN-a-myext-x-private", "en-a-myext-b-another",
        "ar-a-aaa-b-bbb-a-ccc",
    ];
    for (built, text) in examples {
        let parsed = LanguageTag::<&str>::try_from(text)?;
        assert_eq!(built.as_str(), text);
        assert_eq!(reading(&built), reading(&parsed), "{text}");
    }
    Ok(())
}

#[test]
fn tags_of_every_kind_and_with_both_extensions_read_as_their_parse() -> anyhow::Result<()> {
    let examples = built![tag:
        "zh-min-nan", "EN-gb-OED", "X-A-B-C",
        "de-DE-u-attr-co-phonebk", "ja-t-it-m0-xxx-v21a-2007", "en-u-c1-abc", "ja-t-m0",
        "zh-abc-def-ghi", "de-1996-1996", "EN-latn-us",
    ];
    for (built, text) in examples {
        let parsed = LanguageTag::<&str>::try_from(text)?;
        assert_eq!(built.as_str(), text);
        assert_eq!(reading(&built), reading(&parsed), "{text}");
    }
    Ok(())
}

#[test]
fn the_ranges_of_rfc_4647_equal_their_parse() -> anyhow::Result<()> {
    for (built, text) in built![basic_range: "*", "de", "de-a", "de-1996", "de-de", "DE-ch"] {
        assert_eq!(built.as_str(), text);
        assert_eq!(built, BasicRange::<&str>::try_from(text)?);
    }
    for (built, text) in built![extended_range: "de-*-DE", "*-GB", "en-*", "*-*", "de-*-DE-1996", "de-DE"] {
        assert_eq!(built.as_str(), text);
        assert_eq!(built, ExtendedRange::<&str>::try_from(text)?);
    }
    Ok(())
}

/// RFC 4647 section 3.3.1 and section 3.3.2 give these matches and mismatches.
#[test]
fn built_ranges_filter_built_tags_as_rfc_4647_describes() {
    let basic = endonym::basic_range!("de-de");
    assert!(basic.matches(&endonym::tag!("de-DE-1996")));
    assert!(basic.matches(&endonym::tag!("de-DE")));
    assert!(!basic.matches(&endonym::tag!("de-Deva")));
    assert!(!basic.matches(&endonym::tag!("de-Latn-DE")));
    let extended = endonym::extended_range!("de-*-DE");
    for matched in [
        endonym::tag!("de-DE"),
        endonym::tag!("de-de"),
        endonym::tag!("de-Latn-DE"),
        endonym::tag!("de-Latf-DE"),
        endonym::tag!("de-DE-x-goethe"),
        endonym::tag!("de-Latn-DE-1996"),
        endonym::tag!("de-Deva-DE"),
    ] {
        assert!(extended.matches(&matched), "{matched}");
    }
    for unmatched in [endonym::tag!("de"), endonym::tag!("de-x-DE"), endonym::tag!("de-Deva")] {
        assert!(!extended.matches(&unmatched), "{unmatched}");
    }
}
