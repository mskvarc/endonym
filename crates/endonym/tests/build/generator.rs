//! Parts of a tag generated as text from the ABNF of RFC 5646 section 2.1, with every subtag in its position, no repeated variant or singleton, and extensions in random order.

use proptest::{
    collection::{btree_map, btree_set, vec},
    option,
    prelude::*,
};

/// The parts of a generated `langtag`, each subtag without its leading `-`.
#[derive(Debug, Clone)]
pub(crate) struct GeneratedParts {
    /// The primary language subtag in mixed case, of two or three letters or of four to eight letters.
    pub(crate) language: String,
    /// The extended language subtag, after a primary language of two or three letters only.
    pub(crate) extlang: Option<String>,
    /// The script subtag of four letters; `None` for parts without one.
    pub(crate) script: Option<String>,
    /// The region subtag, two letters or three digits; `None` for parts without one.
    pub(crate) region: Option<String>,
    /// The variant subtags, none repeated.
    pub(crate) variants: Vec<String>,
    /// Each extension as its singleton and its subtags, no singleton repeated, in random order.
    pub(crate) extensions: Vec<(String, Vec<String>)>,
    /// The private use subtags; empty for a tag without a private use section.
    pub(crate) private_use: Vec<String>,
}

/// Parts of a well-formed `langtag` that RFC 5646 section 2.2 leaves valid whatever the registry holds, in mixed case where repeats cannot arise.
pub(crate) fn parts() -> impl Strategy<Value = GeneratedParts> {
    let language = prop_oneof![("[a-zA-Z]{2,3}", option::of("[a-zA-Z]{3}")), ("[a-zA-Z]{4,8}", Just(None))];
    let variants = btree_set("[a-z0-9]{5,8}|[0-9][a-z0-9]{3}", 0..4).prop_flat_map(|variants| Just(variants.into_iter().collect::<Vec<_>>()).prop_shuffle());
    let extensions = btree_map("[0-9a-wyz]", vec("[a-zA-Z0-9]{2,8}", 1..3), 0..4)
        .prop_flat_map(|extensions| Just(extensions.into_iter().collect::<Vec<_>>()).prop_shuffle());
    (
        language,
        option::of("[a-zA-Z]{4}"),
        option::of("[a-zA-Z]{2}|[0-9]{3}"),
        variants,
        extensions,
        vec("[a-zA-Z0-9]{1,8}", 0..3),
    )
        .prop_map(|((language, extlang), script, region, variants, extensions, private_use)| GeneratedParts {
            language,
            extlang,
            script,
            region,
            variants,
            extensions,
            private_use,
        })
}
