//! Advice on a tag from the registry, which names what RFC 5646 recommends against in a tag that stays valid.

use crate::{
    registry::{
        LanguageRecord,
        Subtag,
        SubtagRegistry,
        prefix_match::{follows_a_prefix, offset_after, with_heads},
    },
    subtag::{Extlang, Language, Script, Variant},
    tag::{LanguageTag, NormalTag, StructureError, TagKey},
};
use alloc::vec::Vec;
use core::slice;

/// A recommendation of RFC 5646 sections 3.1 and 4.1 that the registry shows a tag does not follow; the tag stays valid.
///
/// Only the recommendations the records decide are checked. These cover deprecated tags and subtags, extended languages, the prefixes and order of variants, and suppressed scripts. Others, such as not using `mis` (section 4.1 rule 5), are not checked.
///
/// Advice on a subtag gives the byte offset where the subtag starts in the tag. Advice on a whole tag or on a redundant tag the tag starts with gives none, since either starts at byte 0.
///
/// Not exhaustive, because a later release may give more advice.
///
/// ```
/// use endonym::{
///     registry::{Advice, BundledRegistry, Subtag, advise},
///     tag::LanguageTag,
/// };
///
/// let registry = BundledRegistry;
/// let advice = advise(&registry, &LanguageTag::parse("en-BU")?)?;
/// assert_eq!(
///     advice,
///     [Advice::DeprecatedSubtag {
///         subtag: Subtag::Region("BU".parse()?),
///         offset: 3,
///         preferred_value: Some(Subtag::Region("MM".parse()?)),
///     }]
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Advice<'r> {
    /// The whole tag is a grandfathered or redundant record that is deprecated (RFC 5646 section 3.1.6), such as `i-klingon`; its `Preferred-Value`, when there is one, replaces it.
    DeprecatedTag {
        /// The record's `Preferred-Value`, such as `tlh` for `i-klingon`; `None` when the record names no replacement.
        preferred_value: Option<&'r LanguageTag>,
    },
    /// The tag starts with a redundant tag that has a `Preferred-Value`, such as `sgn-BR` in `sgn-BR-x-foo` (RFC 5646 sections 2.2.8 and 3.1.7). Canonical form replaces only a whole redundant tag (section 4.5), so the start keeps its spelling there.
    BeginsWithRedundantTag {
        /// The redundant tag the tag starts with, the longest when there are several.
        tag: &'r LanguageTag,
        /// The `Preferred-Value` of the redundant tag's record, such as `bzs` for `sgn-BR`.
        preferred_value: &'r LanguageTag,
    },
    /// A subtag whose record is deprecated (RFC 5646 section 3.1.6), such as `BU`; its `Preferred-Value`, when there is one, replaces it.
    DeprecatedSubtag {
        /// The deprecated subtag, tagged with its position in the tag, such as the region `BU`.
        subtag: Subtag,
        /// Byte offset of the subtag in the tag.
        offset: usize,
        /// The subtag its record's `Preferred-Value` names, such as the region `MM` for `BU`; for an extended language, the primary language in use, which is the language that replaces that one when it is itself deprecated, such as `apc` for the `ajp` of `ar-ajp`. `None` when the record names no replacement.
        preferred_value: Option<Subtag>,
    },
    /// An extended language or variant subtag whose preceding text matches none of its record's prefixes under extended filtering (RFC 5646 section 3.1.8, RFC 4647 section 3.3.2), as `1996` in `en-1996`.
    PrefixMismatch {
        /// The extended language or variant subtag that follows none of its prefixes, such as the variant `1996` of `en-1996`.
        subtag: Subtag,
        /// Byte offset of the subtag in the tag.
        offset: usize,
        /// The `Prefix` values of the subtag's record, in registry order; never empty, and exactly one for an extended language.
        prefixes: &'r [LanguageTag],
    },
    /// An extended language subtag, which RFC 5646 sections 2.2.2 and 4.1 recommend replacing, together with the primary language before it, by the primary language subtag its record's `Preferred-Value` names (section 3.1.7), as `hak-CN` for `zh-hak-CN`; the canonical form makes this replacement.
    ExtendedLanguage {
        /// The extended language subtag in lowercase, such as `hak` in `zh-hak-CN`.
        extlang: Extlang,
        /// Byte offset of the extended language subtag in the tag.
        offset: usize,
        /// The primary language subtag that replaces it and the language before it, such as `hak`; when the record's `Preferred-Value` is itself deprecated, the language that replaces that one.
        preferred_value: Language,
    },
    /// A variant written in front of another variant of the tag, though RFC 5646 sections 3.1.8 and 4.1 place it after that one. The variant belongs after the other when the other is named in a `Prefix` of the variant, as `biske` is in a `Prefix` of `1994` (`sl-rozaj-1994-biske` for `sl-rozaj-biske-1994`), or when the variant has no `Prefix` and the other has one, as `fonipa` and `scotland` (`en-fonipa-scotland` for `en-scotland-fonipa`).
    VariantOrder {
        /// The variant written in front of `after`, such as `1994` in `sl-rozaj-1994-biske`.
        variant: Variant,
        /// Byte offset of `variant` in the tag.
        offset: usize,
        /// A later variant of the tag that RFC 5646 places before `variant`, such as `biske` in `sl-rozaj-1994-biske`.
        after: Variant,
    },
    /// A script that the record of the language, or of the extended language, says to leave out (RFC 5646 sections 3.1.9 and 4.1), as `Latn` in `en-Latn`.
    SuppressedScript {
        /// The language or extended language subtag whose record suppresses the script.
        subtag: Subtag,
        /// The script subtag to leave out, held in titlecase, such as `Latn` in `en-Latn`.
        script: Script,
        /// Byte offset of the script subtag in the tag.
        offset: usize,
    },
}

/// The advice of `registry` on `tag`, in the order of the tag. Advice on a deprecated whole tag comes first, then advice on a redundant tag it starts with. Advice on subtags follows in the order the subtags stand, for each deprecated subtag, each extended language subtag the primary language should replace, each extended language or variant subtag that follows none of its prefixes, each variant written before one it belongs after, and a suppressed script.
///
/// A deprecated whole tag with a `Preferred-Value` gets that advice alone, since its replacement changes every component. An extended language inside a redundant tag the tag starts with is advised through that tag.
///
/// Subtags the registry does not register get no advice; [`validate`](crate::registry::validate) reports them.
///
/// The advice is for a tag that passes [`LanguageTag::check_structure`], which every valid tag does.
///
/// ```
/// use endonym::{
///     registry::{Advice, BundledRegistry, Subtag, advise},
///     tag::LanguageTag,
/// };
///
/// let registry = BundledRegistry;
/// let advice = advise(&registry, &LanguageTag::parse("en-Latn")?)?;
/// assert_eq!(
///     advice,
///     [Advice::SuppressedScript {
///         subtag: Subtag::Language("en".parse()?),
///         script: "Latn".parse()?,
///         offset: 3,
///     }]
/// );
/// assert!(advise(&registry, &LanguageTag::parse("sl-rozaj-biske-1994")?)?.is_empty());
/// assert!(advise(&registry, &LanguageTag::parse("de-1996-1996")?).is_err());
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// # Errors
///
/// The [`StructureError`] of a tag that repeats a variant or a singleton, or has an extended language subtag in a reserved position.
pub fn advise<'r, S: AsRef<str>>(registry: &'r (impl SubtagRegistry + ?Sized), tag: &LanguageTag<S>) -> Result<Vec<Advice<'r>>, StructureError> {
    tag.check_structure()?;
    let mut advice = Vec::new();
    if let Some(record) = registry.whole_tag(TagKey::new(tag.as_str()))
        && record.deprecated().is_some()
    {
        advice.push(Advice::DeprecatedTag {
            preferred_value: record.preferred_value(),
        });
        if record.preferred_value().is_some() {
            return Ok(advice);
        }
    }
    if let Some(normal) = tag.as_normal() {
        let redundant_start = longest_redundant_start(registry, tag.as_str());
        let redundant_end = redundant_start.map(|(end, _)| end);
        advice.extend(redundant_start.map(|(_, start)| start));
        advise_components(registry, tag, &normal, redundant_end, &mut advice);
    }
    Ok(advice)
}

/// The redundant record with a `Preferred-Value` that is the longest start of `text`, short of all of it, ending where a subtag ends, with the byte offset where that start ends.
fn longest_redundant_start<'r>(registry: &'r (impl SubtagRegistry + ?Sized), text: &str) -> Option<(usize, Advice<'r>)> {
    text.match_indices('-').rev().find_map(|(end, _)| {
        let record = registry.whole_tag(TagKey::new(text.get(..end)?))?;
        let preferred_value = record.preferred_value()?;
        record.tag().kind().is_normal().then_some((
            end,
            Advice::BeginsWithRedundantTag {
                tag: record.tag(),
                preferred_value,
            },
        ))
    })
}

/// The advice on each component of the normal tag `tag`, read through `normal`, pushed to `advice` in the order of the tag; `redundant_end` is the byte offset where a redundant tag the tag starts with, already advised, ends, `None` when it starts with none.
fn advise_components<'r, S: AsRef<str>>(
    registry: &'r (impl SubtagRegistry + ?Sized),
    tag: &LanguageTag<S>,
    normal: &NormalTag<'_>,
    redundant_end: Option<usize>,
    advice: &mut Vec<Advice<'r>>,
) {
    let language = normal.language();
    if let Some(record) = registry.language(language)
        && record.deprecated().is_some()
    {
        advice.push(deprecated(Subtag::Language(language), 0, record.preferred_value().map(Subtag::Language)));
    }
    for (head, text) in with_heads(tag.as_str(), tag.layout().extlangs()) {
        // Subtags end where the redundant start ends or begin after it, so a subtag that begins before that end lies inside it.
        let place = if redundant_end.is_some_and(|end| head.len() < end) {
            Place::InRedundantStart
        } else {
            Place::AfterRedundantStart
        };
        advise_extlang(registry, Extlang::from_checked(text), head, place, advice);
    }
    if let Some(script) = normal.script() {
        advise_script(registry, script, tag.layout().script().start + 1, suppressor(registry, normal, script), advice);
    }
    if let Some(region) = normal.region()
        && let Some(record) = registry.region(region)
        && record.deprecated().is_some()
    {
        advice.push(deprecated(
            Subtag::Region(region),
            tag.layout().region().start + 1,
            record.preferred_value().map(Subtag::Region),
        ));
    }
    let variants: Vec<Variant> = normal.variants().collect();
    for (position, (head, text)) in with_heads(tag.as_str(), tag.layout().variants()).enumerate() {
        let variant = Variant::from_checked(text);
        advise_variant(registry, variant, head, advice);
        if let Some(after) = variants.get(position + 1..).and_then(|later| belongs_after(registry, variant, later)) {
            advice.push(Advice::VariantOrder {
                variant,
                offset: offset_after(head),
                after,
            });
        }
    }
}

/// The first of `later`, the variants written after `variant`, that RFC 5646 places before it. That is one named in a `Prefix` of `variant` (section 3.1.8), or, for a `variant` without a `Prefix`, one with a `Prefix` (section 4.1 rule 6).
fn belongs_after(registry: &(impl SubtagRegistry + ?Sized), variant: Variant, later: &[Variant]) -> Option<Variant> {
    let prefixes = registry.variant(variant)?.prefixes();
    later.iter().copied().find(|&other| {
        if prefixes.is_empty() {
            registry.variant(other).is_some_and(|record| !record.prefixes().is_empty())
        } else {
            prefixes.iter().any(|prefix| prefix.variants().any(|named| named == other))
        }
    })
}

/// The primary language `language` stands for, which is the `Preferred-Value` of its record when it is deprecated and `language` itself otherwise.
fn current_language(registry: &(impl SubtagRegistry + ?Sized), language: Language) -> Language {
    registry
        .language(language)
        .filter(|record| record.deprecated().is_some())
        .and_then(LanguageRecord::preferred_value)
        .unwrap_or(language)
}

/// Where a subtag stands against the redundant tag the tag starts with, which [`Advice::BeginsWithRedundantTag`] advises on as a whole.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    /// The redundant start holds the subtag.
    InRedundantStart,
    /// The subtag follows the redundant start, or the tag starts with no redundant tag.
    AfterRedundantStart,
}

/// The advice on the extended language subtag `extlang`, which follows the text `head` of its tag and stands at `place`; inside a redundant start, the advice on that tag replaces the advice to use the primary language.
///
/// The replacement named is the primary language in use. An extended language's `Preferred-Value` equals the subtag (RFC 5646 section 2.2.2 rule 3), so when that language is itself deprecated, its own `Preferred-Value` replaces it.
fn advise_extlang<'r>(registry: &'r (impl SubtagRegistry + ?Sized), extlang: Extlang, head: &str, place: Place, advice: &mut Vec<Advice<'r>>) {
    let Some(record) = registry.extlang(extlang) else {
        return;
    };
    let offset = offset_after(head);
    let preferred_value = current_language(registry, record.preferred_value());
    if record.deprecated().is_some() {
        advice.push(deprecated(Subtag::Extlang(extlang), offset, Some(Subtag::Language(preferred_value))));
    } else if place == Place::AfterRedundantStart {
        advice.push(Advice::ExtendedLanguage {
            extlang,
            offset,
            preferred_value,
        });
    }
    let prefixes = slice::from_ref(record.prefix());
    if !follows_a_prefix(prefixes, head) {
        advice.push(Advice::PrefixMismatch {
            subtag: Subtag::Extlang(extlang),
            offset,
            prefixes,
        });
    }
}

/// The language or extended language subtag of `normal` whose record says to leave out `script`, the language first.
fn suppressor(registry: &(impl SubtagRegistry + ?Sized), normal: &NormalTag<'_>, script: Script) -> Option<Subtag> {
    let language = normal.language();
    let suppresses = |suppressed: Option<Script>| suppressed == Some(script);
    if registry.language(language).is_some_and(|record| suppresses(record.suppress_script())) {
        return Some(Subtag::Language(language));
    }
    normal
        .extlangs()
        .find(|&extlang| registry.extlang(extlang).is_some_and(|record| suppresses(record.suppress_script())))
        .map(Subtag::Extlang)
}

/// The advice on the script subtag `script`, at byte `offset` of its tag, which the record of `suppressor`, a language or extended language subtag, may say to leave out.
fn advise_script<'r>(registry: &'r (impl SubtagRegistry + ?Sized), script: Script, offset: usize, suppressor: Option<Subtag>, advice: &mut Vec<Advice<'r>>) {
    if let Some(record) = registry.script(script)
        && record.deprecated().is_some()
    {
        advice.push(deprecated(Subtag::Script(script), offset, record.preferred_value().map(Subtag::Script)));
    }
    if let Some(subtag) = suppressor {
        advice.push(Advice::SuppressedScript { subtag, script, offset });
    }
}

/// The advice on the variant subtag `variant`, which follows the text `head` of its tag.
fn advise_variant<'r>(registry: &'r (impl SubtagRegistry + ?Sized), variant: Variant, head: &str, advice: &mut Vec<Advice<'r>>) {
    let Some(record) = registry.variant(variant) else {
        return;
    };
    let offset = offset_after(head);
    if record.deprecated().is_some() {
        advice.push(deprecated(Subtag::Variant(variant), offset, record.preferred_value().map(Subtag::Variant)));
    }
    let prefixes = record.prefixes();
    if !prefixes.is_empty() && !follows_a_prefix(prefixes, head) {
        advice.push(Advice::PrefixMismatch {
            subtag: Subtag::Variant(variant),
            offset,
            prefixes,
        });
    }
}

/// The advice on a deprecated `subtag`, at byte `offset` of its tag, and the subtag that replaces it.
const fn deprecated<'r>(subtag: Subtag, offset: usize, preferred_value: Option<Subtag>) -> Advice<'r> {
    Advice::DeprecatedSubtag {
        subtag,
        offset,
        preferred_value,
    }
}
