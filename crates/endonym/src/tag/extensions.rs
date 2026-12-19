//! The extensions of a normal tag.

use crate::subtag::{ExtensionSubtag, Singleton, Subtags};
use core::{
    fmt::{self, Formatter},
    iter::FusedIterator,
};
use endonym_grammar::tag::{ExtensionSpan, ExtensionSplit};

/// The extensions of a normal tag in written order (RFC 5646 section 2.2.6).
///
/// ```
/// use endonym::{subtag::Singleton, tag::LanguageTag};
///
/// let tag = LanguageTag::parse("en-A-myext-b-another")?;
/// let singletons: Vec<Singleton> = tag
///     .as_normal()
///     .into_iter()
///     .flat_map(|tag| tag.extensions())
///     .map(|extension| extension.singleton())
///     .collect();
/// assert_eq!(singletons, ["a", "b"]);
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone)]
pub struct Extensions<'a> {
    /// The extensions still to come, as the grammar reads them.
    split: ExtensionSplit<'a>,
}

/// One extension of a normal tag, made of its singleton and the subtags after it (RFC 5646 section 2.2.6).
///
/// ```
/// use endonym::{subtag::Singleton, tag::LanguageTag};
///
/// let tag = LanguageTag::parse("en-US-u-CA-gregory")?;
/// let singleton: Singleton = "U".parse()?;
/// let extension = tag
///     .as_normal()
///     .and_then(|tag| tag.extension(singleton))
///     .ok_or_else(|| anyhow::anyhow!("{tag} has a -u- extension"))?;
/// assert_eq!(extension.as_str(), "u-CA-gregory");
/// assert_eq!(extension.subtags().next(), Some("ca".parse()?));
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Copy)]
pub struct Extension<'a> {
    /// The singleton that starts the extension.
    singleton: Singleton,
    /// Where the extension and its subtags lie in the tag.
    span: ExtensionSpan<'a>,
}

// Shows the text, where a derive would show the parts it is read through.
impl fmt::Debug for Extension<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "Extension({:?})", self.as_str())
    }
}

impl fmt::Display for Extension<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self.as_str(), formatter)
    }
}

impl<'a> Extensions<'a> {
    /// The extensions `split` reads.
    pub(crate) const fn new(split: ExtensionSplit<'a>) -> Extensions<'a> {
        Extensions { split }
    }
}

impl<'a> Iterator for Extensions<'a> {
    type Item = Extension<'a>;

    fn next(&mut self) -> Option<Extension<'a>> {
        self.split.next().map(Extension::new)
    }
}

impl FusedIterator for Extensions<'_> {}

// Lists the extensions still to come; a derive would show the grammar's reading of the text.
impl fmt::Debug for Extensions<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.debug_list().entries(self.clone()).finish()
    }
}

impl<'a> Extension<'a> {
    /// Byte offset of the singleton in the tag.
    pub(crate) const fn offset(&self) -> usize {
        self.span.offset()
    }

    /// The extension the grammar read as `span`.
    const fn new(span: ExtensionSpan<'a>) -> Extension<'a> {
        Extension {
            singleton: Singleton::from_checked_character(span.singleton()),
            span,
        }
    }

    /// The singleton that starts the extension.
    #[must_use]
    pub const fn singleton(&self) -> Singleton {
        self.singleton
    }

    /// The subtags after the singleton, in written order; at least one.
    #[must_use]
    pub fn subtags(&self) -> Subtags<'a, ExtensionSubtag> {
        Subtags::new(self.span.subtags(), ExtensionSubtag::from_checked)
    }

    /// The extension from its singleton through its last subtag, as written.
    #[must_use]
    pub const fn as_str(&self) -> &'a str {
        self.span.as_str()
    }
}

#[cfg(test)]
mod tests {
    use crate::tag::{Extension, Extensions};
    use alloc::{
        string::{String, ToString},
        vec,
        vec::Vec,
    };
    use endonym_grammar::tag::{ExtensionSplit, parse_language_tag};

    /// Each extension of `tag` as its singleton, its text as written and its subtags after the singleton.
    fn read(tag: &str) -> anyhow::Result<Vec<(String, &str, Vec<String>)>> {
        Ok(Extensions::new(ExtensionSplit::new(tag, &parse_language_tag(tag)?))
            .map(|extension: Extension<'_>| {
                (
                    extension.singleton().to_string(),
                    extension.as_str(),
                    extension.subtags().map(|subtag| subtag.to_string()).collect(),
                )
            })
            .collect())
    }

    #[test]
    fn each_extension_has_its_singleton_its_text_and_its_subtags_in_lowercase() -> anyhow::Result<()> {
        assert_eq!(
            read("en-A-BBB-b-cc-DD")?,
            [
                ("a".to_string(), "A-BBB", vec!["bbb".to_string()]),
                ("b".to_string(), "b-cc-DD", vec!["cc".to_string(), "dd".to_string()])
            ]
        );
        Ok(())
    }

    #[test]
    fn a_tag_without_extensions_has_none() -> anyhow::Result<()> {
        assert_eq!(read("en-US-x-a-bb")?, []);
        Ok(())
    }
}
