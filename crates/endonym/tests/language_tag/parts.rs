//! The typed components of a normal tag, written out as text in the case each value holds.

use endonym::tag::{LanguageTag, NormalTag};

/// The components of a normal tag, each value as its text; an absent component is empty.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Parts {
    /// The primary language subtag in lowercase, such as `hy`.
    pub(crate) language: String,
    /// The extended language subtags in lowercase, in written order.
    pub(crate) extlangs: Vec<String>,
    /// The script subtag in titlecase; `None` when the tag has none.
    pub(crate) script: Option<String>,
    /// The region subtag in uppercase; `None` when the tag has none.
    pub(crate) region: Option<String>,
    /// The variant subtags in lowercase, in written order.
    pub(crate) variants: Vec<String>,
    /// Each extension as its singleton and its subtags, in lowercase and in written order.
    pub(crate) extensions: Vec<(String, Vec<String>)>,
    /// The private use subtags after `x` in lowercase; empty when the tag has no private use section.
    pub(crate) private_use: Vec<String>,
}

/// The texts, as owned strings.
pub(crate) fn texts<const N: usize>(texts: [&str; N]) -> Vec<String> {
    texts.map(String::from).into()
}

/// The components of `normal`.
pub(crate) fn parts_of(normal: &NormalTag<'_>) -> Parts {
    Parts {
        language: normal.language().to_string(),
        extlangs: normal.extlangs().map(|extlang| extlang.to_string()).collect(),
        script: normal.script().map(|script| script.to_string()),
        region: normal.region().map(|region| region.to_string()),
        variants: normal.variants().map(|variant| variant.to_string()).collect(),
        extensions: normal
            .extensions()
            .map(|extension| {
                (
                    extension.singleton().to_string(),
                    extension.subtags().map(|subtag| subtag.to_string()).collect(),
                )
            })
            .collect(),
        private_use: normal
            .private_use()
            .map(|private_use| private_use.subtags().map(|subtag| subtag.to_string()).collect())
            .unwrap_or_default(),
    }
}

/// Parses `text`, which must be a well-formed normal tag, into its components.
pub(crate) fn parts(text: &str) -> Parts {
    let tag = LanguageTag::parse(text).unwrap_or_else(|rejected| panic!("{text}: {rejected}"));
    let normal = tag.as_normal().unwrap_or_else(|| panic!("{text}: {:?}", tag.kind()));
    parts_of(&normal)
}
