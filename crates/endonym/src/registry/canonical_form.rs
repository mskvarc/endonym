//! Canonical form of a tag (RFC 5646 section 4.5).

use crate::{
    build::{ExtensionParts, TagParts},
    registry::{LanguageRecord, RegionRecord, ScriptRecord, SubtagRegistry, VariantRecord, WholeTagRecord, extension_form::canonical_subtags},
    subtag::{Extlang, Language, Variant},
    tag::{LanguageTag, NormalTag, ParseError, StructureError, TagKey},
};
use alloc::{collections::BTreeSet, vec::Vec};
use core::{error::Error, fmt};

/// Why a tag has no canonical form, or no extlang form, against a registry (RFC 5646 section 4.5).
///
/// Not exhaustive, because a later release may tell more causes apart.
///
/// ```
/// use endonym::{
///     registry::{BundledRegistry, CanonicalFormError, canonical_form},
///     tag::{LanguageTag, StructureError},
/// };
///
/// let tag = LanguageTag::parse("zh-cmn-yue")?;
/// assert_eq!(
///     canonical_form(&BundledRegistry, &tag),
///     Err(CanonicalFormError::Structure(
///         StructureError::ReservedExtlang {
///             extlang: "yue".parse()?,
///             offset: 7
///         }
///     ))
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CanonicalFormError {
    /// The tag repeats a variant or a singleton, or has an extended language subtag in a reserved position. Section 4.5 starts from a valid tag.
    Structure(StructureError),
    /// The form is no well-formed tag (RFC 5646 section 2.1), because it is longer than [`MAX_LENGTH`](crate::tag::MAX_LENGTH) bytes or is put together from a preferred value or a prefix of a loaded registry that does not fit where it goes. The offset is counted in the text of the form.
    Malformed(ParseError),
    /// The preferred values of a loaded registry replace one another in a cycle, so the tag never settles; RFC 5646 section 3.1.7 rules such chains out of the registry.
    PreferredValueCycle,
}

impl fmt::Display for CanonicalFormError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CanonicalFormError::Structure(error) => fmt::Display::fmt(error, formatter),
            CanonicalFormError::Malformed(error) => fmt::Display::fmt(error, formatter),
            CanonicalFormError::PreferredValueCycle => formatter.write_str("the registry's preferred values replace one another in a cycle"),
        }
    }
}

// The wrapped errors stand for the canonical form error, so their source is its source.
impl Error for CanonicalFormError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            CanonicalFormError::Structure(error) => error.source(),
            CanonicalFormError::Malformed(error) => error.source(),
            CanonicalFormError::PreferredValueCycle => None,
        }
    }
}

impl From<StructureError> for CanonicalFormError {
    fn from(error: StructureError) -> CanonicalFormError {
        CanonicalFormError::Structure(error)
    }
}

impl From<ParseError> for CanonicalFormError {
    fn from(error: ParseError) -> CanonicalFormError {
        CanonicalFormError::Malformed(error)
    }
}

/// The canonical form of `tag` against `registry` (RFC 5646 section 4.5), in the case section 2.1.1 recommends.
///
/// The steps of section 4.5 run in order. The extensions are put in the order of their singletons. A whole grandfathered or redundant tag is replaced by its `Preferred-Value`. Each subtag with a `Preferred-Value` is replaced by it, and a registered extended language subtag replaces the primary language too (section 3.1.7). The steps repeat until they change nothing, so a tag that becomes a redundant tag is replaced as well, as `sgn-DD` gives `sgn-DE` and then `gsg`. The canonical form is therefore canonical itself.
///
/// A tag that only begins with a redundant tag keeps that start, since section 4.5 replaces only a whole tag; [`advise`](crate::registry::advise) names its replacement. A deprecated subtag without a `Preferred-Value` stays, the variants keep their order, a variant that its replacement repeats is written once, and extensions and private use keep their subtags. A `-u-` keyword keeps the type `true` too, so `en-u-kn-true` and `en-u-kn` stay apart, since RFC 6067 section 2.1.1 defines only case and order. The canonical Unicode locale identifier of Unicode Technical Standard #35, which leaves `true` out, is another form.
///
/// ```
/// use endonym::{
///     registry::{BundledRegistry, canonical_form},
///     tag::LanguageTag,
/// };
///
/// let registry = BundledRegistry;
/// for (tag, canonical) in [
///     ("en-BU", "en-MM"),
///     ("i-klingon", "tlh"),
///     ("zh-yue-Hant-HK", "yue-Hant-HK"),
///     ("en-b-ccc-bbb-a-aaa-X-xyz", "en-a-aaa-b-ccc-bbb-x-xyz"),
/// ] {
///     let form = canonical_form(&registry, &LanguageTag::parse(tag)?)?;
///     assert_eq!(form.as_str(), canonical);
/// }
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// # Errors
///
/// A [`CanonicalFormError`], which is [`Structure`](CanonicalFormError::Structure) when the tag fails [`LanguageTag::check_structure`], [`Malformed`](CanonicalFormError::Malformed) when the form outgrows [`MAX_LENGTH`](crate::tag::MAX_LENGTH) or takes a preferred value of a loaded registry that does not fit where it goes, and [`PreferredValueCycle`](CanonicalFormError::PreferredValueCycle) when the preferred values of a loaded registry replace one another in a cycle.
pub fn canonical_form<S: AsRef<str>>(registry: &(impl SubtagRegistry + ?Sized), tag: &LanguageTag<S>) -> Result<LanguageTag, CanonicalFormError> {
    tag.check_structure()?;
    // Brent's cycle detection over the rounds of replacement, which holds two tags however long a loaded registry's chain of preferred values runs. The canonical form is a cycle of one round, a tag the round leaves as it is; when the cycle is found, `rounds` is its length.
    let mut settled = replace(registry, tag)?;
    let mut current = replace(registry, &settled)?;
    let (mut power, mut rounds) = (1_usize, 1_usize);
    while current.as_str() != settled.as_str() {
        if power == rounds {
            settled = current;
            current = replace(registry, &settled)?;
            power = power.saturating_mul(2);
            rounds = 1;
        } else {
            current = replace(registry, &current)?;
            rounds = rounds.saturating_add(1);
        }
    }
    if rounds == 1 {
        Ok(current)
    } else {
        Err(CanonicalFormError::PreferredValueCycle)
    }
}

/// Steps 2 and 3 of RFC 5646 section 4.5 once, writing the result in canonical case and its extensions in order (step 1).
///
/// No grandfathered or redundant tag has extensions, and RFC 5646 section 3.4 item 17 closes both sets, so step 2 finds the same record whether it looks before or after the extensions are put in order.
fn replace<S: AsRef<str>>(registry: &(impl SubtagRegistry + ?Sized), tag: &LanguageTag<S>) -> Result<LanguageTag, CanonicalFormError> {
    match registry.whole_tag(TagKey::new(tag.as_str())).and_then(WholeTagRecord::preferred_value) {
        Some(preferred_value) => replace_subtags(registry, preferred_value),
        None => replace_subtags(registry, tag),
    }
}

/// Step 3 of RFC 5646 section 4.5, which replaces each subtag of `tag` by its `Preferred-Value`. A private use or grandfathered tag comes back in canonical case.
fn replace_subtags<S: AsRef<str>>(registry: &(impl SubtagRegistry + ?Sized), tag: &LanguageTag<S>) -> Result<LanguageTag, CanonicalFormError> {
    tag.check_structure()?;
    let Some(normal) = tag.as_normal() else {
        return Ok(tag.to_canonical_case());
    };
    let (language, extlang) = primary_language(registry, &normal);
    let parts = TagParts::new(language)
        .maybe_extlang(extlang)
        .maybe_script(
            normal
                .script()
                .map(|script| registry.script(script).and_then(ScriptRecord::preferred_value).unwrap_or(script)),
        )
        .maybe_region(
            normal
                .region()
                .map(|region| registry.region(region).and_then(RegionRecord::preferred_value).unwrap_or(region)),
        )
        .variants(variants(registry, &normal))
        .extensions(
            normal
                .extensions()
                .map(|extension| ExtensionParts::new(extension.singleton(), canonical_subtags(&normal, extension)))
                .collect::<Vec<_>>(),
        )
        .private_use(normal.private_use().into_iter().flat_map(|section| section.subtags()).collect::<Vec<_>>());
    Ok(parts.write()?)
}

/// The primary language and extended language subtags of `normal` after step 3. A registered extended language subtag gives way to its `Preferred-Value`, which replaces the primary language (RFC 5646 section 3.1.7), and an unregistered one stays. The primary language then takes its own `Preferred-Value`, as the deprecated `ajp` of `ar-ajp` takes `apc`.
fn primary_language(registry: &(impl SubtagRegistry + ?Sized), normal: &NormalTag<'_>) -> (Language, Option<Extlang>) {
    let extlang = normal.extlangs().next();
    let (language, extlang) = match extlang.and_then(|extlang| registry.extlang(extlang)) {
        Some(record) => (record.preferred_value(), None),
        None => (normal.language(), extlang),
    };
    (
        registry.language(language).and_then(LanguageRecord::preferred_value).unwrap_or(language),
        extlang,
    )
}

/// The variants of `normal` after step 3, in their order; a variant its replacement repeats is kept once, where it first stands, so the form stays valid.
fn variants(registry: &(impl SubtagRegistry + ?Sized), normal: &NormalTag<'_>) -> Vec<Variant> {
    let mut seen = BTreeSet::new();
    normal
        .variants()
        .map(|variant| registry.variant(variant).and_then(VariantRecord::preferred_value).unwrap_or(variant))
        .filter(|&variant| seen.insert(variant))
        .collect()
}
