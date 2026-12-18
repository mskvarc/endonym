//! Where a `-u-` extension, its attributes and its keywords lie, as its parse locates them.

use crate::extension::KeywordSplit;

/// A `-u-` extension that [`parse_unicode_extension`](crate::extension::parse_unicode_extension) has read, with its attributes and then its keywords (Unicode Technical Standard #35 section 3.2, `unicode_locale_extensions`).
///
/// ```
/// use endonym_grammar::{
///     extension::parse_unicode_extension,
///     tag::{ExtensionSplit, parse_language_tag},
/// };
///
/// let tag = "de-DE-u-attr-co-phonebk";
/// let span = parse_unicode_extension(ExtensionSplit::new(tag, &parse_language_tag(tag)?))?;
/// assert_eq!(span.map(|span| span.attributes()), Some("-attr"));
/// let keys: Vec<&str> = span
///     .into_iter()
///     .flat_map(|span| span.keywords())
///     .map(|keyword| keyword.key())
///     .collect();
/// assert_eq!(keys, ["co"]);
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UnicodeExtensionSpan<'a> {
    /// The extension from its singleton through its last subtag.
    text: &'a str,
    /// The attributes, each led by `-`.
    attributes: &'a str,
    /// The keywords, each subtag led by `-`.
    keywords: &'a str,
}

impl<'a> UnicodeExtensionSpan<'a> {
    /// The extension `text`, read as `attributes` followed by `keywords`.
    pub(crate) const fn new(text: &'a str, attributes: &'a str, keywords: &'a str) -> UnicodeExtensionSpan<'a> {
        UnicodeExtensionSpan { text, attributes, keywords }
    }

    /// The extension from its singleton through its last subtag, as written, such as `u-attr-co-phonebk`.
    #[must_use]
    pub const fn as_str(&self) -> &'a str {
        self.text
    }

    /// The attributes, each led by `-`, such as `-attr`; empty when there are none.
    #[must_use]
    pub const fn attributes(&self) -> &'a str {
        self.attributes
    }

    /// The keywords in written order, a repeated key included.
    #[must_use]
    pub fn keywords(&self) -> KeywordSplit<'a> {
        KeywordSplit::new(self.keywords)
    }
}
