//! The registry compiled into the crate.

use crate::registry::{
    ExtlangRecord,
    LanguageRecord,
    RegionRecord,
    ScriptRecord,
    SubtagRegistry,
    VariantRecord,
    WholeTagRecord,
    generated::{
        extlangs::EXTLANGS,
        file_date::FILE_DATE,
        languages::LANGUAGES,
        regions::REGIONS,
        scripts::SCRIPTS,
        variants::VARIANTS,
        whole_tags::WHOLE_TAGS,
    },
};
use jiff::civil::Date;

/// The IANA Language Subtag Registry (RFC 5646 section 3.1) this release of the crate was built with, as static tables, so nothing is read or decoded at runtime.
///
/// A newer registry comes with a new patch release, or is loaded at runtime as an [`OwnedRegistry`](crate::registry::OwnedRegistry).
///
/// ```
/// use endonym::{
///     registry::{BundledRegistry, SubtagRegistry, validate},
///     tag::LanguageTag,
/// };
/// use jiff::civil::date;
///
/// let registry = BundledRegistry;
/// assert_eq!(registry.file_date(), date(2026, 11, 30));
/// assert!(validate(&registry, &LanguageTag::parse("zh-yue-HK")?).is_ok());
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct BundledRegistry;

impl SubtagRegistry for BundledRegistry {
    fn file_date(&self) -> Date {
        FILE_DATE
    }

    fn languages(&self) -> &[LanguageRecord] {
        &LANGUAGES
    }

    fn extlangs(&self) -> &[ExtlangRecord] {
        &EXTLANGS
    }

    fn scripts(&self) -> &[ScriptRecord] {
        &SCRIPTS
    }

    fn regions(&self) -> &[RegionRecord] {
        &REGIONS
    }

    fn variants(&self) -> &[VariantRecord] {
        &VARIANTS
    }

    fn whole_tags(&self) -> &[WholeTagRecord] {
        &WHOLE_TAGS
    }
}

#[cfg(test)]
mod tests {
    use crate::registry::{BundledRegistry, ExtlangRecord, SubtagRegistry, VariantRecord};
    use endonym_grammar::tag::parse_language_tag;

    #[test]
    fn every_bundled_tag_has_the_layout_its_text_parses_to() -> anyhow::Result<()> {
        let registry = BundledRegistry;
        let prefixes = registry
            .extlangs()
            .iter()
            .map(ExtlangRecord::prefix)
            .chain(registry.variants().iter().flat_map(VariantRecord::prefixes));
        let whole_tags = registry
            .whole_tags()
            .iter()
            .flat_map(|record| [Some(record.tag()), record.preferred_value()])
            .flatten();
        let mut checked = 0;
        for tag in prefixes.chain(whole_tags) {
            assert_eq!(tag.layout(), parse_language_tag(tag.as_str())?, "{tag}");
            checked += 1;
        }
        assert_eq!(checked, 259 + 190 + 93 + 46);
        Ok(())
    }
}
