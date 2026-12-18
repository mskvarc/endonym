//! Tags drawn from the bundled IANA Language Subtag Registry, one or more per record.

use endonym::registry::{BundledRegistry, ScriptRecord, SubtagRange, SubtagRegistry, WholeTagRecord};
use std::fmt::Display;

/// Tags spelled from every record of the bundled registry, by record type in lookup order. Each language subtag stands alone, each extended language subtag after its prefix, each script and region after `und`, each variant after each of its prefixes (after `und` when it has none), and each grandfathered and redundant tag as registered.
///
/// A record that registers a range, such as `qaa..qtz`, gives no tag. Nearly nine in ten tags are a bare primary language, which is also the commonest shape of tag in use.
pub(crate) fn registry_corpus() -> Vec<String> {
    let registry = BundledRegistry;
    let languages = registry
        .languages()
        .iter()
        .filter_map(|record| single(record.subtags()))
        .map(|language| language.to_string());
    let extlangs = registry
        .extlangs()
        .iter()
        .map(|record| format!("{}-{}", record.prefix(), record.subtags().first()));
    let scripts = registry
        .scripts()
        .iter()
        .map(ScriptRecord::subtags)
        .filter_map(single)
        .map(|script| format!("und-{script}"));
    let regions = registry
        .regions()
        .iter()
        .filter_map(|record| single(record.subtags()))
        .map(|region| format!("und-{region}"));
    let variants = registry.variants().iter().flat_map(|record| {
        let variant = record.subtags().first();
        let prefixes: Vec<String> = match record.prefixes() {
            [] => vec![String::from("und")],
            prefixes => prefixes.iter().map(ToString::to_string).collect(),
        };
        prefixes.into_iter().map(move |prefix| format!("{prefix}-{variant}"))
    });
    let whole_tags = registry.whole_tags().iter().map(WholeTagRecord::tag).map(ToString::to_string);
    languages
        .chain(extlangs)
        .chain(scripts)
        .chain(regions)
        .chain(variants)
        .chain(whole_tags)
        .collect()
}

/// The one subtag `range` registers; `None` for a range of several.
fn single<T: Copy + PartialEq + Display>(range: SubtagRange<T>) -> Option<T> {
    (range.first() == range.last()).then(|| range.first())
}
