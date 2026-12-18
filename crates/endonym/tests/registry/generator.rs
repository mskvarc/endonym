//! Tags drawn from the bundled registry. Each subtag is one the registry registers in its position, or one generated from the ABNF of RFC 5646 section 2.1 that it mostly does not register, and extensions and private use are generated from the ABNF.

use endonym::registry::{BundledRegistry, SubtagRegistry, WholeTagRecord};
use proptest::{
    collection::{btree_map, vec},
    option,
    prelude::*,
    sample::{select, subsequence},
};
use std::fmt::Display;

/// The text of each of `values`, in order.
fn texts<T: Display>(values: impl Iterator<Item = T>) -> Vec<String> {
    values.map(|value| value.to_string()).collect()
}

/// The languages, extended languages, scripts, regions and variants the bundled registry registers, each the first subtag of its record.
struct Registered {
    /// The first subtag of each language record in lookup order, such as `qaa` for the range `qaa..qtz`.
    languages: Vec<String>,
    /// The subtag of each extended language record in lookup order, such as `yue`.
    extlangs: Vec<String>,
    /// The first subtag of each script record in lookup order, in titlecase, such as `Latn`.
    scripts: Vec<String>,
    /// The first subtag of each region record in lookup order, in uppercase, such as `DE` or `419`.
    regions: Vec<String>,
    /// The subtag of each variant record in lookup order, such as `1996`.
    variants: Vec<String>,
}

impl Registered {
    /// The registered subtags of the bundled registry.
    fn new() -> Registered {
        let registry = BundledRegistry;
        Registered {
            languages: texts(registry.languages().iter().map(|record| record.subtags().first())),
            extlangs: texts(registry.extlangs().iter().map(|record| record.subtags().first())),
            scripts: texts(registry.scripts().iter().map(|record| record.subtags().first())),
            regions: texts(registry.regions().iter().map(|record| record.subtags().first())),
            variants: texts(registry.variants().iter().map(|record| record.subtags().first())),
        }
    }
}

/// The language, extended language, script, region, variants, extensions and private use subtags of a `langtag`, each subtag without its leading `-`.
type LangtagParts = (
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Vec<String>,
    Vec<(String, Vec<String>)>,
    Vec<String>,
);

/// The text of a `langtag` from its parts.
fn langtag_text((language, extlang, script, region, variants, extensions, private_use): LangtagParts) -> String {
    let mut text = language;
    for subtag in extlang.iter().chain(&script).chain(&region).chain(&variants) {
        text.push('-');
        text.push_str(subtag);
    }
    for (singleton, subtags) in extensions {
        text.push('-');
        text.push_str(&singleton);
        for subtag in subtags {
            text.push('-');
            text.push_str(&subtag);
        }
    }
    if !private_use.is_empty() {
        text.push_str("-x");
        for subtag in private_use {
            text.push('-');
            text.push_str(&subtag);
        }
    }
    text
}

/// Extensions with distinct singletons, in random order.
fn extensions() -> impl Strategy<Value = Vec<(String, Vec<String>)>> {
    btree_map("[0-9a-wyz]", vec("[a-zA-Z0-9]{2,8}", 1..3), 0..3).prop_flat_map(|extensions| Just(extensions.into_iter().collect::<Vec<_>>()).prop_shuffle())
}

/// The subtags of a private use section; none for a tag without one.
fn private_use() -> impl Strategy<Value = Vec<String>> {
    prop_oneof![2 => Just(Vec::new()), 1 => vec("[a-zA-Z0-9]{1,8}", 1..3)]
}

/// A registered subtag of `registered`, or one generated from `pattern`, three times in four the former.
fn subtag(registered: Vec<String>, pattern: &'static str) -> impl Strategy<Value = String> {
    prop_oneof![3 => select(registered), 1 => pattern]
}

/// A well-formed tag, which is mostly a `langtag` of registered and generated subtags where a variant may repeat, and otherwise a grandfathered or redundant tag of the registry or a private use tag.
pub(crate) fn tag() -> impl Strategy<Value = String> {
    let registered = Registered::new();
    let whole_tags = texts(BundledRegistry.whole_tags().iter().map(WholeTagRecord::tag));
    let langtag = (
        subtag(registered.languages, "[a-zA-Z]{2,3}"),
        option::weighted(0.2, subtag(registered.extlangs, "[a-zA-Z]{3}")),
        option::of(subtag(registered.scripts, "[a-zA-Z]{4}")),
        option::of(subtag(registered.regions, "[a-zA-Z]{2}|[0-9]{3}")),
        vec(subtag(registered.variants, "[a-zA-Z0-9]{5,8}|[0-9][a-zA-Z0-9]{3}"), 0..3),
        extensions(),
        private_use(),
    )
        .prop_map(langtag_text);
    prop_oneof![
        8 => langtag,
        1 => select(whole_tags),
        1 => vec("[a-zA-Z0-9]{1,8}", 1..3).prop_map(|subtags| format!("x-{}", subtags.join("-"))),
    ]
}

/// A valid tag, which is a `langtag` of registered subtags without a repeated variant, or a grandfathered or redundant tag of the registry.
pub(crate) fn valid_tag() -> impl Strategy<Value = String> {
    let registered = Registered::new();
    let whole_tags = texts(BundledRegistry.whole_tags().iter().map(WholeTagRecord::tag));
    let langtag = (
        select(registered.languages),
        option::weighted(0.2, select(registered.extlangs)),
        option::of(select(registered.scripts)),
        option::of(select(registered.regions)),
        subsequence(registered.variants, 0..3),
        extensions(),
        private_use(),
    )
        .prop_map(langtag_text);
    prop_oneof![9 => langtag, 1 => select(whole_tags)]
}
