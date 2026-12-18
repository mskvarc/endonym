//! Extlang form of a tag (RFC 5646 section 4.5).

use crate::{
    registry::{CanonicalFormError, ExtlangRecord, SubtagRegistry, canonical_form, extlang_record::prefixed},
    subtag::Extlang,
    tag::LanguageTag,
};

/// The extlang form of `tag` against `registry` (RFC 5646 section 4.5), in the case section 2.1.1 recommends. It is the canonical form, with the `Prefix` of the extended language record written before a primary language that is also an extended language subtag.
///
/// The extlang form suits matching where the prefix helps (RFC 5646 section 4.1.2). The extlang form of `hak-CN` is `zh-hak-CN`, whose canonical form is `hak-CN` again.
///
/// ```
/// use endonym::{
///     registry::{BundledRegistry, extlang_form},
///     tag::LanguageTag,
/// };
///
/// let registry = BundledRegistry;
/// for (tag, form) in [
///     ("hak-CN", "zh-hak-CN"),
///     ("zh-yue-HK", "zh-yue-HK"),
///     ("en-US", "en-US"),
/// ] {
///     assert_eq!(
///         extlang_form(&registry, &LanguageTag::parse(tag)?)?.as_str(),
///         form
///     );
/// }
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// # Errors
///
/// A [`CanonicalFormError`] when the tag has no canonical form, or when the prefix and the canonical form together make no valid tag, because the result is longer than [`MAX_LENGTH`](crate::tag::MAX_LENGTH) bytes or the prefix pushes an unregistered extended language subtag into a reserved position.
pub fn extlang_form<S: AsRef<str>>(registry: &(impl SubtagRegistry + ?Sized), tag: &LanguageTag<S>) -> Result<LanguageTag, CanonicalFormError> {
    let canonical = canonical_form(registry, tag)?;
    let Some(prefix) = extlang_prefix(registry, &canonical) else {
        return Ok(canonical);
    };
    let form = prefixed(prefix.to_canonical_case().as_str(), canonical.as_str())?;
    form.check_structure()?;
    Ok(form)
}

/// The `Prefix` of the extended language record of the primary language of `tag`; `None` when the tag has no primary language, or the registry registers it as no extended language subtag.
fn extlang_prefix<'r>(registry: &'r (impl SubtagRegistry + ?Sized), tag: &LanguageTag) -> Option<&'r LanguageTag> {
    let extlang: Extlang = tag.language()?.as_str().parse().ok()?;
    registry.extlang(extlang).map(ExtlangRecord::prefix)
}
