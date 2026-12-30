//! Canonical form (RFC 5646 section 4.5) against the bundled registry and against small loaded ones, with the examples of sections 4.5 and 3.1.7.

use endonym::{
    registry::{BundledRegistry, CanonicalFormError, OwnedRegistry, SubtagRegistry, canonical_form},
    tag::{LanguageTag, MAX_LENGTH, ParseErrorKind, StructureError},
};

/// The canonical form of `text` against the bundled registry, as text.
fn canonical(text: &str) -> anyhow::Result<String> {
    Ok(canonical_form(&BundledRegistry, &LanguageTag::<&str>::try_from(text)?)?.to_string())
}

/// The error of the canonical form of `text` against `registry`.
fn refusal(registry: &impl SubtagRegistry, text: &str) -> anyhow::Result<Option<CanonicalFormError>> {
    Ok(canonical_form(registry, &LanguageTag::<&str>::try_from(text)?).err())
}

/// The registry of the `File-Date` record and `records`.
fn registry(records: &str) -> anyhow::Result<OwnedRegistry> {
    Ok(OwnedRegistry::from_text(&format!("File-Date: 2026-11-30\n%%\n{records}"))?)
}

/// "en-BU" is valid but not canonical, since 'BU' maps to 'MM' (RFC 5646 section 4.5).
#[test]
fn a_deprecated_region_is_replaced_by_its_preferred_value() -> anyhow::Result<()> {
    assert_eq!(canonical("en-BU")?, "en-MM");
    assert_eq!(canonical("de-DD")?, "de-DE");
    assert_eq!(canonical("fr-ZR")?, "fr-CD");
    assert_eq!(canonical("ar-YD")?, "ar-YE");
    Ok(())
}

/// "zh-cmn-Hans-CN" is Mandarin Chinese in Simplified script as used in China, written "cmn-Hans-CN" in canonical form (RFC 5646 Appendix A).
#[test]
fn an_extended_language_tag_of_appendix_a_becomes_its_primary_language() -> anyhow::Result<()> {
    assert_eq!(canonical("zh-cmn-Hans-CN")?, "cmn-Hans-CN");
    Ok(())
}

/// 'iw' is withdrawn in favour of 'he' (RFC 5646 section 3.1.7), and section 4.5 step 3 replaces subtags of every type.
#[test]
fn a_deprecated_language_script_and_variant_are_replaced() -> anyhow::Result<()> {
    assert_eq!(canonical("iw-IL")?, "he-IL");
    assert_eq!(canonical("ja-Latn-hepburn-heploc")?, "ja-Latn-hepburn-alalc97");
    assert_eq!(canonical("iw-Hebr-BU-1996")?, "he-Hebr-MM-1996");
    Ok(())
}

/// RFC 5646 section 4.5 step 2 and its examples "no-nyn" to "nn", "i-klingon" to "tlh" and "zh-hakka" to "hak".
#[test]
fn a_grandfathered_tag_is_replaced_by_its_preferred_value() -> anyhow::Result<()> {
    for (tag, form) in [
        ("i-klingon", "tlh"),
        ("no-nyn", "nn"),
        ("zh-hakka", "hak"),
        ("art-lojban", "jbo"),
        ("en-GB-oed", "en-GB-oxendict"),
        ("I-KLINGON", "tlh"),
    ] {
        assert_eq!(canonical(tag)?, form, "{tag}");
    }
    Ok(())
}

/// "zh-hak" is replaced with 'hak' (RFC 5646 section 4.5 step 3), and "zh-yue-Hant-HK" can be canonicalized to "yue-Hant-HK" (section 3.1.7).
#[test]
fn an_extended_language_replaces_the_primary_language() -> anyhow::Result<()> {
    for (tag, form) in [
        ("zh-hak", "hak"),
        ("zh-yue-HK", "yue-HK"),
        ("zh-yue-Hant-HK", "yue-Hant-HK"),
        ("zh-hak-CN", "hak-CN"),
    ] {
        assert_eq!(canonical(tag)?, form, "{tag}");
    }
    Ok(())
}

/// RFC 5646 section 4.5 step 3 replaces the primary language with the extended language's Preferred-Value whatever the language is, so a prefix the extended language does not follow is lost.
#[test]
fn an_extended_language_replaces_a_primary_language_it_does_not_follow() -> anyhow::Result<()> {
    assert_eq!(canonical("en-yue")?, "yue");
    Ok(())
}

/// The extended language 'ajp' maps to the primary language 'ajp', which is deprecated in favour of 'apc'; RFC 5646 section 2.2.2 rule 3 keeps an extended language's Preferred-Value identical to it, so the registry cannot shorten the chain.
#[test]
fn the_primary_language_an_extended_language_gives_takes_its_own_preferred_value() -> anyhow::Result<()> {
    assert_eq!(canonical("ar-ajp")?, "apc");
    assert_eq!(canonical("ajp-SY")?, "apc-SY");
    Ok(())
}

#[test]
fn an_unregistered_extended_language_stays() -> anyhow::Result<()> {
    assert_eq!(canonical("zh-abc-CN")?, "zh-abc-CN");
    Ok(())
}

/// RFC 5646 section 4.5 step 2 replaces a redundant tag, read literally only a whole one, so a longer tag keeps its start.
#[test]
fn a_redundant_tag_is_replaced_only_when_it_is_the_whole_tag() -> anyhow::Result<()> {
    assert_eq!(canonical("sgn-BR")?, "bzs");
    assert_eq!(canonical("zh-cmn-Hans")?, "cmn-Hans");
    assert_eq!(canonical("sgn-BR-x-foo")?, "sgn-BR-x-foo");
    assert_eq!(canonical("zh-Hant")?, "zh-Hant");
    Ok(())
}

/// `DD` maps to `DE`, and `sgn-DE` is a redundant tag that maps to `gsg`. The steps repeat until the tag settles, so the canonical form is canonical itself.
#[test]
fn a_tag_that_becomes_a_redundant_tag_is_replaced_again() -> anyhow::Result<()> {
    assert_eq!(canonical("sgn-DD")?, "gsg");
    assert_eq!(canonical("sgn-DE")?, "gsg");
    assert_eq!(canonical("gsg")?, "gsg");
    Ok(())
}

/// RFC 5646 section 4.5 step 1, with its example of a tag not in canonical form.
#[test]
fn extensions_are_ordered_by_singleton_and_keep_their_subtags() -> anyhow::Result<()> {
    assert_eq!(canonical("en-b-ccc-bbb-a-aaa-X-xyz")?, "en-a-aaa-b-ccc-bbb-x-xyz");
    assert_eq!(canonical("en-a-aaa-b-ccc-bbb-x-xyz")?, "en-a-aaa-b-ccc-bbb-x-xyz");
    assert_eq!(canonical("de-u-co-phonebk-1-abc")?, "de-1-abc-u-co-phonebk");
    Ok(())
}

/// A tag or subtag deprecated without a Preferred-Value is canonical (RFC 5646 section 4.5).
#[test]
fn a_deprecated_subtag_or_tag_without_a_preferred_value_stays() -> anyhow::Result<()> {
    assert_eq!(canonical("sr-CS")?, "sr-CS");
    assert_eq!(canonical("ru-SU")?, "ru-SU");
    assert_eq!(canonical("zh-min")?, "zh-min");
    Ok(())
}

/// RFC 5646 section 4.5 lets a processor reorder variants; this one keeps the order written.
#[test]
fn variants_keep_their_order() -> anyhow::Result<()> {
    assert_eq!(canonical("sl-1994-rozaj-biske")?, "sl-1994-rozaj-biske");
    Ok(())
}

/// 'heploc' maps to 'alalc97', which the tag already holds, and the variant written twice would make the form invalid (RFC 5646 section 2.2.5 rule 5).
#[test]
fn a_variant_its_replacement_repeats_is_written_once() -> anyhow::Result<()> {
    assert_eq!(canonical("ja-Latn-alalc97-heploc")?, "ja-Latn-alalc97");
    assert_eq!(canonical("ja-Latn-heploc-alalc97")?, "ja-Latn-alalc97");
    Ok(())
}

/// RFC 5646 section 4.5 lets a processor regularize case, following section 2.1.1; suppressing a script is advice (section 4.1), not canonicalization.
#[test]
fn the_form_is_in_canonical_case_and_keeps_a_suppressed_script() -> anyhow::Result<()> {
    assert_eq!(canonical("EN-latn-us")?, "en-Latn-US");
    assert_eq!(canonical("i-default")?, "i-default");
    assert_eq!(canonical("I-DEFAULT")?, "i-default");
    assert_eq!(canonical("X-Private-USE")?, "x-private-use");
    Ok(())
}

/// RFC 5646 sections 2.2.5 rule 5 and 2.2.2 rule 4 make these tags invalid whatever the registry holds.
#[test]
fn a_tag_with_a_structural_defect_is_refused() -> anyhow::Result<()> {
    let refused = |text: &str| refusal(&BundledRegistry, text);
    assert_eq!(
        refused("de-1996-1996")?,
        Some(CanonicalFormError::Structure(StructureError::DuplicateVariant {
            variant: "1996".parse()?,
            offset: 8
        }))
    );
    assert_eq!(
        refused("zh-cmn-yue")?,
        Some(CanonicalFormError::Structure(StructureError::ReservedExtlang {
            extlang: "yue".parse()?,
            offset: 7
        }))
    );
    assert_eq!(
        refused("en-a-aaa-A-bbb")?,
        Some(CanonicalFormError::Structure(StructureError::DuplicateSingleton {
            singleton: "a".parse()?,
            offset: 9
        }))
    );
    Ok(())
}

/// 'heploc' gives way to 'alalc97', one byte longer, so a tag of `MAX_LENGTH` bytes outgrows the limit RFC 5646 section 4.4.1 asks to document.
#[test]
fn a_form_longer_than_the_limit_is_refused() -> anyhow::Result<()> {
    let text = format!("ja-Latn-hepburn-heploc-x-ab{}", "-a".repeat(32_754));
    assert_eq!(text.len(), MAX_LENGTH);
    let error = canonical_form(&BundledRegistry, &LanguageTag::<&str>::try_from(text.as_str())?).err();
    assert!(matches!(error, Some(CanonicalFormError::Malformed(error)) if error.kind() == ParseErrorKind::TooLong));
    Ok(())
}

/// When 'YY' later maps to 'ZZ', the registry MUST map 'XX' to 'ZZ' too (RFC 5646 section 3.1.7). A loaded registry that does not still gets the end of the chain.
#[test]
fn a_chain_of_preferred_values_of_a_loaded_registry_is_followed_to_its_end() -> anyhow::Result<()> {
    let registry = registry(concat!(
        "Type: language\nSubtag: aa\nDescription: A\nAdded: 2005-10-16\nDeprecated: 2020-01-01\nPreferred-Value: bb\n%%\n",
        "Type: language\nSubtag: bb\nDescription: B\nAdded: 2005-10-16\nDeprecated: 2021-01-01\nPreferred-Value: cc\n%%\n",
        "Type: language\nSubtag: cc\nDescription: C\nAdded: 2005-10-16\n",
    ))?;
    assert_eq!(canonical_form(&registry, &LanguageTag::<&str>::try_from("aa-DE")?)?.as_str(), "cc-DE");
    Ok(())
}

#[test]
fn preferred_values_of_a_loaded_registry_that_replace_one_another_are_refused() -> anyhow::Result<()> {
    let registry = registry(concat!(
        "Type: language\nSubtag: aa\nDescription: A\nAdded: 2005-10-16\nDeprecated: 2020-01-01\nPreferred-Value: bb\n%%\n",
        "Type: language\nSubtag: bb\nDescription: B\nAdded: 2005-10-16\nDeprecated: 2020-01-01\nPreferred-Value: aa\n",
    ))?;
    assert_eq!(refusal(&registry, "aa")?, Some(CanonicalFormError::PreferredValueCycle));
    assert_eq!(refusal(&registry, "bb-x-private")?, Some(CanonicalFormError::PreferredValueCycle));
    Ok(())
}

/// A registry of the three-letter languages `aaa` onward, `links` of them, each deprecated in favour of the next; the last names `last` as its `Preferred-Value`, or nothing.
fn chain(links: usize, last: Option<&str>) -> anyhow::Result<OwnedRegistry> {
    let letters = |index: usize| -> String {
        [index / 676, index / 26 % 26, index % 26]
            .iter()
            .map(|&letter| char::from(b"abcdefghijklmnopqrstuvwxyz"[letter]))
            .collect()
    };
    let records: Vec<String> = (0..links)
        .map(|index| {
            let preferred_value = if index + 1 < links {
                Some(letters(index + 1))
            } else {
                last.map(str::to_owned)
            };
            let replaced = preferred_value.map_or_else(String::new, |value| format!("Deprecated: 2020-01-01\nPreferred-Value: {value}\n"));
            format!("Type: language\nSubtag: {}\nDescription: A\nAdded: 2005-10-16\n{replaced}", letters(index))
        })
        .collect();
    registry(&records.join("%%\n"))
}

#[test]
fn a_long_chain_of_preferred_values_is_followed_and_a_long_cycle_refused() -> anyhow::Result<()> {
    let settles = chain(3000, None)?;
    assert_eq!(canonical_form(&settles, &LanguageTag::<&str>::try_from("aaa-DE")?)?.as_str(), "elj-DE");
    let cycles = chain(3000, Some("bbb"))?;
    assert_eq!(refusal(&cycles, "aaa-DE")?, Some(CanonicalFormError::PreferredValueCycle));
    Ok(())
}

/// RFC 6067 section 2.1.1 and RFC 6497 section 2.3 define the canonical form of their extensions, which RFC 5646 section 4.5 leaves to the documents that define them.
#[test]
fn the_u_and_t_extensions_take_the_canonical_order_their_documents_define() -> anyhow::Result<()> {
    assert_eq!(canonical("en-u-co-phonebk-ca-gregory")?, "en-u-ca-gregory-co-phonebk");
    assert_eq!(canonical("de-u-zzz-aaa-co-phonebk")?, "de-u-aaa-zzz-co-phonebk");
    assert_eq!(canonical("ja-t-it-m0-xxx-h0-hybrid")?, "ja-t-it-h0-hybrid-m0-xxx");
    assert_eq!(canonical("und-Cyrl-t-und-LATN-m0-ungegn")?, "und-Cyrl-t-und-latn-m0-ungegn");
    assert_eq!(
        canonical("en-u-nu-thai-ca-buddhist-t-it-m0-xxx-h0-hybrid")?,
        "en-t-it-h0-hybrid-m0-xxx-u-ca-buddhist-nu-thai"
    );
    Ok(())
}

/// RFC 6067 section 2.1.1 and RFC 6497 section 2.3 make the order of subtags within a keyword or a field significant.
#[test]
fn the_subtags_of_a_keyword_or_a_field_keep_their_order() -> anyhow::Result<()> {
    assert_eq!(canonical("en-u-ca-islamic-civil")?, "en-u-ca-islamic-civil");
    assert_eq!(canonical("ja-t-it-m0-xxx-v21a-2007")?, "ja-t-it-m0-xxx-v21a-2007");
    Ok(())
}

/// RFC 6067 section 2.1.1 and RFC 6497 section 2.3 define case and order alone, so the `true` that Unicode Technical Standard #35 removes from its own canonical form stays.
#[test]
fn a_type_or_field_value_of_true_stays() -> anyhow::Result<()> {
    assert_eq!(canonical("en-u-kn-true")?, "en-u-kn-true");
    assert_eq!(canonical("en-u-kn")?, "en-u-kn");
    assert_eq!(canonical("en-u-KN-True-ca-gregory")?, "en-u-ca-gregory-kn-true");
    assert_eq!(canonical("ja-t-it-m0-true")?, "ja-t-it-m0-true");
    Ok(())
}

#[test]
fn an_extension_that_breaks_its_own_grammar_keeps_its_subtags_as_written() -> anyhow::Result<()> {
    assert_eq!(canonical("en-u-co-c1-abc")?, "en-u-co-c1-abc");
    assert_eq!(canonical("ja-t-m0")?, "ja-t-m0");
    Ok(())
}

/// A grandfathered tag with a Preferred-Value is replaced by it, and one without stays as the registry spells it (RFC 5646 section 4.5 step 2).
#[test]
fn a_grandfathered_tag_takes_its_preferred_value_or_stays() -> anyhow::Result<()> {
    assert_eq!(canonical("zh-min-nan")?, "nan");
    assert_eq!(canonical("ZH-MIN-NAN")?, "nan");
    assert_eq!(canonical("cel-gaulish")?, "cel-gaulish");
    assert_eq!(canonical("I-ENOCHIAN")?, "i-enochian");
    Ok(())
}
