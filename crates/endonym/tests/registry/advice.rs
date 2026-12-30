//! Advice of the bundled registry on deprecated subtags and tags, prefixes, suppressed scripts and redundant starts.

use endonym::{
    registry::{Advice, BundledRegistry, OwnedRegistry, Subtag, SubtagRegistry, advise},
    tag::{LanguageTag, MAX_LENGTH, StructureError},
};

/// The kind of an [`Advice`], which tells apart two pieces of advice that name the same subtags.
#[derive(Debug, PartialEq, Eq)]
enum Kind {
    /// [`Advice::DeprecatedTag`].
    DeprecatedTag,
    /// [`Advice::BeginsWithRedundantTag`].
    RedundantStart,
    /// [`Advice::DeprecatedSubtag`].
    DeprecatedSubtag,
    /// [`Advice::PrefixMismatch`].
    PrefixMismatch,
    /// [`Advice::ExtendedLanguage`].
    ExtendedLanguage,
    /// [`Advice::VariantOrder`].
    VariantOrder,
    /// [`Advice::SuppressedScript`].
    SuppressedScript,
}

/// Advice as its kind, the subtag or tag it names, the byte offset it gives, `None` for advice on a tag, and the replacement, prefixes or other subtag it gives, as text.
type Given = (Kind, String, Option<usize>, Vec<String>);

/// The advice of `registry` on `text`, each as [`on_tag`] or [`at`] writes one.
fn advice_of(registry: &(impl SubtagRegistry + ?Sized), text: &str) -> anyhow::Result<Vec<Given>> {
    let tag = LanguageTag::<&str>::try_from(text)?;
    advise(registry, &tag)?
        .into_iter()
        .map(|advice| match advice {
            Advice::DeprecatedTag { preferred_value } => Ok((
                Kind::DeprecatedTag,
                text.to_owned(),
                None,
                preferred_value.iter().map(ToString::to_string).collect(),
            )),
            Advice::BeginsWithRedundantTag { tag, preferred_value } => {
                Ok((Kind::RedundantStart, tag.to_string(), None, Vec::from([preferred_value.to_string()])))
            }
            Advice::DeprecatedSubtag {
                subtag,
                offset,
                preferred_value,
            } => Ok((
                Kind::DeprecatedSubtag,
                subtag.to_string(),
                Some(offset),
                preferred_value.iter().map(Subtag::to_string).collect(),
            )),
            Advice::PrefixMismatch { subtag, offset, prefixes } => Ok((
                Kind::PrefixMismatch,
                subtag.to_string(),
                Some(offset),
                prefixes.iter().map(ToString::to_string).collect(),
            )),
            Advice::ExtendedLanguage {
                extlang,
                offset,
                preferred_value,
            } => Ok((
                Kind::ExtendedLanguage,
                extlang.to_string(),
                Some(offset),
                Vec::from([preferred_value.to_string()]),
            )),
            Advice::VariantOrder { variant, offset, after } => Ok((Kind::VariantOrder, variant.to_string(), Some(offset), Vec::from([after.to_string()]))),
            Advice::SuppressedScript { subtag, script, offset } => {
                Ok((Kind::SuppressedScript, subtag.to_string(), Some(offset), Vec::from([script.to_string()])))
            }
            other => Err(anyhow::anyhow!("advice this test does not know: {other:?}")),
        })
        .collect()
}

/// The advice of the bundled registry on `text`.
fn advice(text: &str) -> anyhow::Result<Vec<Given>> {
    advice_of(&BundledRegistry, text)
}

/// Advice of `kind` on the whole or the start `tag` of a tag that gives `values`, as [`advice`] gives it.
fn on_tag(kind: Kind, tag: &str, values: &[&str]) -> Given {
    (kind, tag.to_owned(), None, values.iter().map(|value| (*value).to_owned()).collect())
}

/// Advice of `kind` that names `subtag`, is given at byte `offset` and gives `values`, as [`advice`] gives it.
fn at(offset: usize, kind: Kind, subtag: &str, values: &[&str]) -> Given {
    (kind, subtag.to_owned(), Some(offset), values.iter().map(|value| (*value).to_owned()).collect())
}

/// "is-1994" is not appropriate, and "sl-rozaj-biske-1994" is the form to use in place of "sl-1994-rozaj-biske" (RFC 5646 section 3.1.8).
#[test]
fn a_variant_that_follows_none_of_its_prefixes_is_a_prefix_mismatch() -> anyhow::Result<()> {
    assert_eq!(advice("en-1996")?, [at(3, Kind::PrefixMismatch, "1996", &["de"])]);
    let resian = ["sl-rozaj", "sl-rozaj-biske", "sl-rozaj-njiva", "sl-rozaj-osojs", "sl-rozaj-solba"];
    assert_eq!(advice("is-1994")?, [at(3, Kind::PrefixMismatch, "1994", &resian)]);
    assert_eq!(
        advice("sl-1994-rozaj-biske")?,
        [at(3, Kind::PrefixMismatch, "1994", &resian), at(3, Kind::VariantOrder, "1994", &["rozaj"])]
    );
    Ok(())
}

/// Other subtags may stand between a variant and its prefix, as in "sl-IT-rozaj" (RFC 5646 section 3.1.8).
#[test]
fn a_variant_after_its_prefix_gets_no_advice() -> anyhow::Result<()> {
    assert_eq!(advice("sl-rozaj-biske-1994")?, []);
    assert_eq!(advice("sl-IT-rozaj")?, []);
    assert_eq!(advice("de-CH-1996")?, []);
    Ok(())
}

/// The primary language subtag is recommended over the extended language form (RFC 5646 sections 2.2.2 and 4.1). Section 3.1.7 asks an implementation that maps extended languages to do so consistently, as the canonical form does.
#[test]
fn an_extended_language_is_advised_its_primary_language() -> anyhow::Result<()> {
    assert_eq!(advice("zh-hak-CN")?, [at(3, Kind::ExtendedLanguage, "hak", &["hak"])]);
    assert_eq!(advice("sgn-ase-US")?, [at(4, Kind::ExtendedLanguage, "ase", &["ase"])]);
    Ok(())
}

/// An extended language subtag follows its prefix, the primary language that encompasses it (RFC 5646 section 2.2.2).
#[test]
fn an_extended_language_after_another_language_is_a_prefix_mismatch() -> anyhow::Result<()> {
    assert_eq!(
        advice("en-yue")?,
        [at(3, Kind::ExtendedLanguage, "yue", &["yue"]), at(3, Kind::PrefixMismatch, "yue", &["zh"])]
    );
    Ok(())
}

/// "1994" SHOULD follow the variants of its prefixes (RFC 5646 section 3.1.8), so the tag ought to be "sl-rozaj-biske-1994" and not "sl-rozaj-1994-biske".
#[test]
fn a_variant_before_a_variant_of_its_prefixes_is_out_of_order() -> anyhow::Result<()> {
    assert_eq!(advice("sl-rozaj-1994-biske")?, [at(9, Kind::VariantOrder, "1994", &["biske"])]);
    Ok(())
}

/// "en-scotland-fonipa" is correctly ordered, since general purpose variants follow the variants that have a Prefix (RFC 5646 section 4.1 rule 6).
#[test]
fn a_general_purpose_variant_before_a_prefixed_one_is_out_of_order() -> anyhow::Result<()> {
    assert_eq!(advice("en-fonipa-scotland")?, [at(3, Kind::VariantOrder, "fonipa", &["scotland"])]);
    assert_eq!(advice("en-scotland-fonipa")?, []);
    assert_eq!(advice("sl-IT-rozaj-biske-1994")?, []);
    Ok(())
}

/// The registry holds `zh-yue` as a redundant tag, deprecated in favour of `yue`.
#[test]
fn an_extended_language_tag_that_was_registered_whole_begins_with_a_redundant_tag() -> anyhow::Result<()> {
    assert_eq!(advice("zh-yue-HK")?, [on_tag(Kind::RedundantStart, "zh-yue", &["yue"])]);
    Ok(())
}

/// Virtually all English is in the Latin script, so "en-Latn" adds nothing (RFC 5646 section 3.1.9).
#[test]
fn a_script_the_language_suppresses_is_advised_against() -> anyhow::Result<()> {
    assert_eq!(advice("en-Latn")?, [at(3, Kind::SuppressedScript, "en", &["Latn"])]);
    assert_eq!(advice("is-Latn")?, [at(3, Kind::SuppressedScript, "is", &["Latn"])]);
    assert_eq!(advice("en-Cyrl")?, []);
    assert_eq!(advice("sr-Latn")?, []);
    Ok(())
}

#[test]
fn a_deprecated_subtag_is_advised_against_with_its_preferred_value() -> anyhow::Result<()> {
    assert_eq!(advice("en-BU")?, [at(3, Kind::DeprecatedSubtag, "BU", &["MM"])]);
    assert_eq!(advice("de-DD")?, [at(3, Kind::DeprecatedSubtag, "DD", &["DE"])]);
    assert_eq!(advice("iw")?, [at(0, Kind::DeprecatedSubtag, "iw", &["he"])]);
    assert_eq!(advice("ja-Latn-hepburn-heploc")?, [at(16, Kind::DeprecatedSubtag, "heploc", &["alalc97"])]);
    Ok(())
}

/// A deprecated extended language subtag is replaced by the primary language subtag identical to it (RFC 5646 section 3.1.7).
#[test]
fn a_deprecated_extended_language_names_its_primary_language() -> anyhow::Result<()> {
    assert_eq!(advice("ar-ajp")?, [at(3, Kind::DeprecatedSubtag, "ajp", &["apc"])]);
    Ok(())
}

#[test]
fn a_deprecated_whole_tag_is_advised_against_with_its_preferred_value() -> anyhow::Result<()> {
    assert_eq!(advice("i-klingon")?, [on_tag(Kind::DeprecatedTag, "i-klingon", &["tlh"])]);
    assert_eq!(advice("en-GB-oed")?, [on_tag(Kind::DeprecatedTag, "en-GB-oed", &["en-GB-oxendict"])]);
    assert_eq!(advice("sgn-BR")?, [on_tag(Kind::DeprecatedTag, "sgn-BR", &["bzs"])]);
    assert_eq!(advice("zh-cmn-Hans")?, [on_tag(Kind::DeprecatedTag, "zh-cmn-Hans", &["cmn-Hans"])]);
    assert_eq!(advice("i-default")?, []);
    Ok(())
}

/// RFC 5646 section 4.5 replaces a redundant tag only when it is the whole tag, so a longer tag keeps its spelling and the advice names the redundant start.
#[test]
fn a_tag_that_begins_with_a_redundant_tag_is_advised_its_preferred_value() -> anyhow::Result<()> {
    assert_eq!(advice("sgn-BR-x-foo")?, [on_tag(Kind::RedundantStart, "sgn-BR", &["bzs"])]);
    assert_eq!(advice("zh-cmn-Hans-CN")?, [on_tag(Kind::RedundantStart, "zh-cmn-Hans", &["cmn-Hans"])]);
    assert_eq!(advice("zh-Hant-TW")?, []);
    Ok(())
}

#[test]
fn private_use_and_unregistered_subtags_get_no_advice() -> anyhow::Result<()> {
    assert_eq!(advice("x-whatever")?, []);
    assert_eq!(advice("xx-Abcd-AB-abcde")?, []);
    Ok(())
}

#[test]
fn advice_comes_in_the_order_of_the_tag() -> anyhow::Result<()> {
    assert_eq!(
        advice("iw-Hebr-BU-1996")?,
        [
            at(0, Kind::DeprecatedSubtag, "iw", &["he"]),
            at(3, Kind::SuppressedScript, "iw", &["Hebr"]),
            at(8, Kind::DeprecatedSubtag, "BU", &["MM"]),
            at(11, Kind::PrefixMismatch, "1996", &["de"])
        ]
    );
    Ok(())
}

/// A deprecated record without a `Preferred-Value` has no replacement to name (RFC 5646 section 3.1.6), and section 2.2.8 gives a regular grandfathered tag its meaning as a whole, so `min` in `zh-min` gets no advice of its own.
#[test]
fn a_deprecated_whole_tag_without_a_preferred_value_names_none() -> anyhow::Result<()> {
    assert_eq!(advice("i-enochian")?, [on_tag(Kind::DeprecatedTag, "i-enochian", &[])]);
    assert_eq!(advice("zh-min")?, [on_tag(Kind::DeprecatedTag, "zh-min", &[])]);
    Ok(())
}

#[test]
fn a_deprecated_script_is_advised_against_with_its_preferred_value() -> anyhow::Result<()> {
    let registry = OwnedRegistry::from_text(concat!(
        "File-Date: 2026-11-30\n%%\n",
        "Type: language\nSubtag: ja\nDescription: Japanese\nAdded: 2005-10-16\n%%\n",
        "Type: script\nSubtag: Qaai\nDescription: Inherited\nAdded: 2005-10-16\nDeprecated: 2007-07-28\nPreferred-Value: Zinh\n%%\n",
        "Type: script\nSubtag: Zinh\nDescription: Inherited\nAdded: 2009-04-03\n",
    ))?;
    assert_eq!(advice_of(&registry, "ja-Qaai")?, [at(3, Kind::DeprecatedSubtag, "Qaai", &["Zinh"])]);
    assert_eq!(advice_of(&registry, "ja-Zinh")?, []);
    Ok(())
}

/// A Prefix that names the variant itself can never match, and the variant never belongs after itself.
#[test]
fn a_variant_named_in_its_own_prefix_is_not_advised_after_itself() -> anyhow::Result<()> {
    let registry = OwnedRegistry::from_text(concat!(
        "File-Date: 2026-11-30\n%%\n",
        "Type: language\nSubtag: en\nDescription: English\nAdded: 2005-10-16\n%%\n",
        "Type: variant\nSubtag: abcde\nDescription: Test\nAdded: 2026-11-30\nPrefix: en-abcde\n",
    ))?;
    assert_eq!(advice_of(&registry, "en-abcde")?, [at(3, Kind::PrefixMismatch, "abcde", &["en-abcde"])]);
    Ok(())
}

/// The bundled registry has no redundant tag that ends right before an extended language subtag, but a loaded one can. The subtag begins after the redundant start, so it gets advice of its own.
#[test]
fn an_extended_language_right_after_a_redundant_start_is_advised_its_language() -> anyhow::Result<()> {
    let registry = OwnedRegistry::from_text(concat!(
        "File-Date: 2026-11-30\n%%\n",
        "Type: language\nSubtag: zh\nDescription: Chinese\nAdded: 2005-10-16\n%%\n",
        "Type: language\nSubtag: cmn\nDescription: Mandarin Chinese\nAdded: 2009-07-29\n%%\n",
        "Type: language\nSubtag: yue\nDescription: Yue Chinese\nAdded: 2009-07-29\n%%\n",
        "Type: extlang\nSubtag: yue\nDescription: Yue Chinese\nAdded: 2009-07-29\nPreferred-Value: yue\nPrefix: zh\n%%\n",
        "Type: redundant\nTag: zh\nDescription: Chinese\nAdded: 2005-10-16\nPreferred-Value: cmn\n",
    ))?;
    assert_eq!(
        advice_of(&registry, "zh-yue")?,
        [on_tag(Kind::RedundantStart, "zh", &["cmn"]), at(3, Kind::ExtendedLanguage, "yue", &["yue"])]
    );
    Ok(())
}

#[test]
fn a_tag_that_fails_its_structure_check_is_refused() -> anyhow::Result<()> {
    let error = advise(&BundledRegistry, &LanguageTag::<&str>::try_from("sl-rozaj-1994-1994")?).err();
    assert_eq!(
        error,
        Some(StructureError::DuplicateVariant {
            variant: "1994".parse()?,
            offset: 14
        })
    );
    Ok(())
}

/// A tag of the greatest length that repeats one variant is refused at its first repeat.
#[test]
fn the_longest_tag_of_repeated_variants_is_refused_at_the_first_repeat() -> anyhow::Result<()> {
    let text = format!("sl{}", "-1994".repeat((MAX_LENGTH - 2) / 5));
    let error = advise(&BundledRegistry, &LanguageTag::<&str>::try_from(text.as_str())?).err();
    assert!(matches!(error, Some(StructureError::DuplicateVariant { offset: 8, .. })), "{error:?}");
    Ok(())
}
