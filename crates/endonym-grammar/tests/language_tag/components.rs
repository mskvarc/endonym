//! The text of each component of a parsed normal tag, located through its layout.

use endonym_grammar::tag::{TagKind, parse_language_tag};

/// The text of each component of a normal tag; an absent component is empty, and every component after the language keeps its leading `-`.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Components<'t> {
    /// The primary language subtag as written, the one component without a leading `-`.
    pub(crate) language: &'t str,
    /// The extended language subtags, each led by `-`.
    pub(crate) extlangs: &'t str,
    /// The script subtag led by `-`; empty when the tag has none.
    pub(crate) script: &'t str,
    /// The region subtag led by `-`; empty when the tag has none.
    pub(crate) region: &'t str,
    /// The variant subtags, each led by `-`.
    pub(crate) variants: &'t str,
    /// The extensions, each of their subtags led by `-`.
    pub(crate) extensions: &'t str,
    /// The private use section from the `-` before its `x` to the end of the tag; empty when the tag has none.
    pub(crate) private_use: &'t str,
}

/// Parses `text`, which must be a well-formed normal tag, into the text of its components.
pub(crate) fn components(text: &str) -> Components<'_> {
    let layout = parse_language_tag(text).unwrap_or_else(|error| panic!("{text}: {error}"));
    assert_eq!(layout.kind(), TagKind::Normal, "{text}");
    Components {
        language: text.get(layout.language()).unwrap(),
        extlangs: text.get(layout.extlangs()).unwrap(),
        script: text.get(layout.script()).unwrap(),
        region: text.get(layout.region()).unwrap(),
        variants: text.get(layout.variants()).unwrap(),
        extensions: text.get(layout.extensions()).unwrap(),
        private_use: text.get(layout.extensions().end..).unwrap(),
    }
}
