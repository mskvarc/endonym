//! The `-u-` extension of a tag.

use crate::{
    extension::{Key, Keyword, Keywords},
    subtag::{ExtensionSubtag, Subtags},
};
use core::fmt;
use endonym_grammar::extension::UnicodeExtensionSpan;

/// The `-u-` extension of a tag, the Unicode locale extension of RFC 6067, read with the grammar of Unicode Technical Standard #35 section 3.2. It holds attributes, then keywords.
///
/// ```
/// use endonym::tag::LanguageTag;
///
/// let tag = LanguageTag::parse("de-DE-u-attr-co-phonebk")?;
/// let unicode = tag
///     .unicode_extension()?
///     .ok_or_else(|| anyhow::anyhow!("{tag} has a -u- extension"))?;
/// assert!(unicode.attributes().eq(["attr"]));
/// let collation = unicode.keyword("co".parse()?);
/// assert_eq!(
///     collation.and_then(|keyword| keyword.types().next()),
///     Some("phonebk".parse()?)
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Copy)]
pub struct UnicodeExtension<'a> {
    /// Where the attributes and keywords lie in the tag.
    span: UnicodeExtensionSpan<'a>,
}

// Shows the text, where a derive would show the parts it is read through.
impl fmt::Debug for UnicodeExtension<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "UnicodeExtension({:?})", self.as_str())
    }
}

impl fmt::Display for UnicodeExtension<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self.as_str(), formatter)
    }
}

impl<'a> UnicodeExtension<'a> {
    /// The extension the grammar read as `span`.
    pub(crate) const fn new(span: UnicodeExtensionSpan<'a>) -> UnicodeExtension<'a> {
        UnicodeExtension { span }
    }

    /// The extension from its singleton through its last subtag, as written, such as `u-attr-co-phonebk`.
    #[must_use]
    pub const fn as_str(&self) -> &'a str {
        self.span.as_str()
    }

    /// The attributes, in written order, a repeated attribute included; RFC 6067 section 2.1 gives meaning only to an attribute's first occurrence.
    #[must_use]
    pub fn attributes(&self) -> Subtags<'a, ExtensionSubtag> {
        Subtags::new(self.span.attributes(), ExtensionSubtag::from_checked)
    }

    /// The keywords, in written order, a repeated key included.
    #[must_use]
    pub fn keywords(&self) -> Keywords<'a> {
        Keywords::new(self.span.keywords())
    }

    /// The first keyword whose key is `key`, compared regardless of case; `None` when no keyword has that key.
    ///
    /// RFC 6067 section 2.1 gives meaning only to the first keyword of a key, so a later one is never returned.
    ///
    /// ```
    /// use endonym::tag::LanguageTag;
    ///
    /// let tag = LanguageTag::parse("en-u-ca-gregory-ca-buddhist")?;
    /// let key = "CA".parse()?;
    /// let calendar = tag
    ///     .unicode_extension()?
    ///     .and_then(|unicode| unicode.keyword(key));
    /// assert_eq!(
    ///     calendar.and_then(|keyword| keyword.types().next()),
    ///     Some("gregory".parse()?)
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn keyword(&self, key: Key) -> Option<Keyword<'a>> {
        self.keywords().find(|keyword| keyword.key() == key)
    }
}

#[cfg(test)]
mod tests {
    use crate::extension::UnicodeExtension;
    use alloc::{
        string::{String, ToString},
        vec::Vec,
    };
    use endonym_grammar::{
        extension::parse_unicode_extension,
        tag::{ExtensionSplit, parse_language_tag},
    };

    /// The `-u-` extension of `tag`; an error when `tag` is refused or has no such extension.
    fn unicode(tag: &str) -> anyhow::Result<UnicodeExtension<'_>> {
        let span = parse_unicode_extension(ExtensionSplit::new(tag, &parse_language_tag(tag)?))?;
        span.map(UnicodeExtension::new).ok_or_else(|| anyhow::anyhow!("no -u- extension in {tag:?}"))
    }

    #[test]
    fn attributes_are_read_in_lowercase_and_the_text_as_written() -> anyhow::Result<()> {
        let unicode = unicode("en-u-ATTR-foo-ca-gregory")?;
        assert_eq!(unicode.as_str(), "u-ATTR-foo-ca-gregory");
        let attributes: Vec<String> = unicode.attributes().map(|attribute| attribute.to_string()).collect();
        assert_eq!(attributes, ["attr", "foo"]);
        Ok(())
    }

    #[test]
    fn a_key_finds_its_first_keyword_in_any_case() -> anyhow::Result<()> {
        let unicode = unicode("en-u-ca-gregory-CA-buddhist")?;
        let types: Option<Vec<String>> = unicode
            .keyword("Ca".parse()?)
            .map(|keyword| keyword.types().map(|subtag| subtag.to_string()).collect());
        assert_eq!(types, Some(["gregory".to_string()].to_vec()));
        assert!(unicode.keyword("nu".parse()?).is_none());
        Ok(())
    }
}
