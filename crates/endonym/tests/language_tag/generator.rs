//! Well-formed tags generated from the ABNF of RFC 5646 section 2.1, kept as their parts, and the same text in another case.

use proptest::{collection::vec, option, prelude::*, sample::select};
use std::iter;

/// The parts of a generated `langtag`, each subtag in the case it was generated in and without its leading `-`.
#[derive(Debug, Clone)]
pub(crate) struct Langtag {
    /// The primary language subtag, two or three letters before extended language subtags or four to eight letters alone.
    pub(crate) language: String,
    /// The extended language subtags; up to three, two of them in positions RFC 5646 section 2.2.2 reserves.
    pub(crate) extlangs: Vec<String>,
    /// The script subtag of four letters; `None` for a tag without one.
    pub(crate) script: Option<String>,
    /// The region subtag, two letters or three digits; `None` for a tag without one.
    pub(crate) region: Option<String>,
    /// The variant subtags; one may repeat.
    pub(crate) variants: Vec<String>,
    /// Each extension as its singleton and its subtags; a singleton may repeat.
    pub(crate) extensions: Vec<(String, Vec<String>)>,
    /// The private use subtags after `x`; empty when the tag has no private use section.
    pub(crate) private_use: Vec<String>,
}

impl Langtag {
    /// The tag as text, each subtag in the case it was generated in.
    pub(crate) fn text(&self) -> String {
        let extensions = led(self.extensions.iter().flat_map(|(singleton, subtags)| iter::once(singleton).chain(subtags)));
        let private_use = if self.private_use.is_empty() {
            String::new()
        } else {
            format!("-x{}", led(&self.private_use))
        };
        format!(
            "{}{}{}{}{}{extensions}{private_use}",
            self.language,
            led(&self.extlangs),
            led(&self.script),
            led(&self.region),
            led(&self.variants)
        )
    }
}

/// The subtags, each led by `-`.
fn led<'s>(subtags: impl IntoIterator<Item = &'s String>) -> String {
    subtags.into_iter().flat_map(|subtag| ["-", subtag.as_str()]).collect()
}

/// A well-formed `langtag` in mixed case, with up to three extended language subtags, repeated variants and repeated singletons among its possibilities.
pub(crate) fn langtag() -> impl Strategy<Value = Langtag> {
    let language = prop_oneof![("[a-zA-Z]{2,3}", vec("[a-zA-Z]{3}", 0..=3)), ("[a-zA-Z]{4,8}", Just(Vec::new()))];
    let region = prop_oneof!["[a-zA-Z]{2}", "[0-9]{3}"];
    let variant = prop_oneof![
        "[a-zA-Z0-9]{5,8}",
        "[0-9][a-zA-Z0-9]{3}",
        select(&["rozaj", "ROZAJ", "1996"][..]).prop_map(String::from),
    ];
    let extension = ("[0-9a-wyzA-WYZ]", vec("[a-zA-Z0-9]{2,8}", 1..4));
    let private_use = prop_oneof![Just(Vec::new()), vec("[a-zA-Z0-9]{1,8}", 1..4)];
    (
        language,
        option::of("[a-zA-Z]{4}"),
        option::of(region),
        vec(variant, 0..4),
        vec(extension, 0..4),
        private_use,
    )
        .prop_map(|((language, extlangs), script, region, variants, extensions, private_use)| Langtag {
            language,
            extlangs,
            script,
            region,
            variants,
            extensions,
            private_use,
        })
}

/// A well-formed `privateuse` tag, `x` in either case followed by one to five private use subtags.
pub(crate) fn private_use_tag() -> impl Strategy<Value = String> {
    ("[xX]", vec("[a-zA-Z0-9]{1,8}", 1..6)).prop_map(|(singleton, subtags)| format!("{singleton}{}", led(&subtags)))
}

/// `text` with each ASCII letter in a case chosen at random.
pub(crate) fn recased(text: String) -> impl Strategy<Value = String> {
    vec(any::<bool>(), text.len()).prop_map(move |uppercase| {
        text.chars()
            .zip(uppercase)
            .map(|(character, upper)| {
                if upper {
                    character.to_ascii_uppercase()
                } else {
                    character.to_ascii_lowercase()
                }
            })
            .collect()
    })
}
