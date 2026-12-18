//! The one capability every registry-backed check reads the registry through.

use crate::{
    registry::{ExtlangRecord, LanguageRecord, RegionRecord, ScriptRecord, VariantRecord, WholeTagRecord, subtag_value::find, whole_tag_record},
    subtag::{Extlang, Language, Region, Script, Variant},
    tag::TagKey,
};
use jiff::civil::Date;

/// The records of an IANA Language Subtag Registry (RFC 5646 section 3.1), listed by type and looked up by subtag or tag.
#[doc = ""]
#[cfg_attr(
    feature = "bundled-registry",
    doc = "[`validate`](crate::registry::validate), [`advise`](crate::registry::advise), [`canonical_form`](crate::registry::canonical_form) and [`extlang_form`](crate::registry::extlang_form) read a registry through this capability alone, so they work alike on the [`BundledRegistry`](struct@crate::registry::BundledRegistry) of the `bundled-registry` feature and on an [`OwnedRegistry`](crate::registry::OwnedRegistry) loaded at runtime."
)]
#[cfg_attr(
    not(feature = "bundled-registry"),
    doc = "[`validate`](crate::registry::validate), [`advise`](crate::registry::advise), [`canonical_form`](crate::registry::canonical_form) and [`extlang_form`](crate::registry::extlang_form) read a registry through this capability alone, so they work alike on the `BundledRegistry` of the `bundled-registry` feature and on an [`OwnedRegistry`](crate::registry::OwnedRegistry) loaded at runtime."
)]
///
/// An implementation lists each type's records in lookup order, by the length of their first subtag and then by subtag, and whole tags by [`TagKey`]. No subtag or tag is in two records. The trait is sealed, and the two registries of this crate are its only implementations, so it can grow without breaking a caller.
///
/// ```
/// use endonym::registry::{BundledRegistry, SubtagRegistry};
///
/// let registry = BundledRegistry;
/// assert_eq!(registry.file_date().to_string(), "2026-11-30");
/// assert!(registry.region("DE".parse()?).is_some());
/// assert!(registry.region("AB".parse()?).is_none());
/// # Ok::<(), anyhow::Error>(())
/// ```
pub trait SubtagRegistry: sealed::Sealed {
    /// The date of the registry, from its `File-Date` record (RFC 5646 section 3.1.2). Validity holds as of this date.
    fn file_date(&self) -> Date;

    /// The language records, in lookup order.
    fn languages(&self) -> &[LanguageRecord];

    /// The extended language records, in lookup order.
    fn extlangs(&self) -> &[ExtlangRecord];

    /// The script records, in lookup order.
    fn scripts(&self) -> &[ScriptRecord];

    /// The region records, in lookup order.
    fn regions(&self) -> &[RegionRecord];

    /// The variant records, in lookup order.
    fn variants(&self) -> &[VariantRecord];

    /// The grandfathered and redundant records, in the order of their tags' [`TagKey`].
    fn whole_tags(&self) -> &[WholeTagRecord];

    /// The record that registers `language`, alone or in a range such as `qaa..qtz`; `None` when the registry does not.
    fn language(&self, language: Language) -> Option<&LanguageRecord> {
        find(self.languages(), LanguageRecord::subtags, language)
    }

    /// The record that registers `extlang` as an extended language subtag; `None` when the registry does not.
    fn extlang(&self, extlang: Extlang) -> Option<&ExtlangRecord> {
        find(self.extlangs(), ExtlangRecord::subtags, extlang)
    }

    /// The record that registers `script`, alone or in a range such as `Qaaa..Qabx`; `None` when the registry does not.
    fn script(&self, script: Script) -> Option<&ScriptRecord> {
        find(self.scripts(), ScriptRecord::subtags, script)
    }

    /// The record that registers `region`, alone or in a range such as `QM..QZ`; `None` when the registry does not.
    fn region(&self, region: Region) -> Option<&RegionRecord> {
        find(self.regions(), RegionRecord::subtags, region)
    }

    /// The record that registers `variant`; `None` when the registry does not.
    fn variant(&self, variant: Variant) -> Option<&VariantRecord> {
        find(self.variants(), VariantRecord::subtags, variant)
    }

    /// The grandfathered or redundant record of the whole tag `tag`, compared regardless of case; `None` when `tag` is neither.
    fn whole_tag(&self, tag: &TagKey) -> Option<&WholeTagRecord> {
        whole_tag_record::find(self.whole_tags(), tag)
    }
}

/// The seal of [`SubtagRegistry`], a supertrait no code outside the crate can name, so no code outside it can implement the registry.
mod sealed {
    #[cfg(feature = "bundled-registry")]
    use crate::registry::BundledRegistry;
    use crate::registry::OwnedRegistry;

    /// Implemented by the registries of this crate alone.
    pub trait Sealed {}

    #[cfg(feature = "bundled-registry")]
    impl Sealed for BundledRegistry {}

    impl Sealed for OwnedRegistry {}
}
