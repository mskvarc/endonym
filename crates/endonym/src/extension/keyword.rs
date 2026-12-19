//! The keywords of a `-u-` extension.

use crate::{
    extension::Key,
    subtag::{ExtensionSubtag, Subtags},
};
use core::{
    fmt::{self, Debug, Formatter},
    iter::FusedIterator,
};
use endonym_grammar::extension::{KeywordSpan, KeywordSplit};

/// The keywords of a `-u-` extension in written order (RFC 6067 section 2.1), a repeated key included.
///
/// RFC 6067 section 2.1 gives meaning only to the first keyword of a key, which [`UnicodeExtension::keyword`](crate::extension::UnicodeExtension::keyword) returns.
///
/// ```
/// use endonym::{extension::Key, tag::LanguageTag};
///
/// let tag = LanguageTag::parse("en-u-CA-islamic-civil-nu-arab")?;
/// let keys: Vec<Key> = tag
///     .unicode_extension()?
///     .into_iter()
///     .flat_map(|unicode| unicode.keywords())
///     .map(|keyword| keyword.key())
///     .collect();
/// assert_eq!(keys, ["ca", "nu"]);
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone)]
pub struct Keywords<'a> {
    /// The keywords still to come, as the grammar reads them.
    split: KeywordSplit<'a>,
}

/// One keyword of a `-u-` extension, made of its key and the type subtags after it (RFC 6067 section 2.1).
///
/// A key may stand without type subtags; Unicode Technical Standard #35 reads such a keyword as having the type `true`.
///
/// ```
/// use endonym::tag::LanguageTag;
///
/// let tag = LanguageTag::parse("ar-u-ca-islamic-civil")?;
/// let keyword = tag
///     .unicode_extension()?
///     .and_then(|unicode| unicode.keywords().next())
///     .ok_or_else(|| anyhow::anyhow!("{tag} has a keyword"))?;
/// assert_eq!(keyword.key(), "ca");
/// assert!(keyword.types().eq(["islamic", "civil"]));
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Copy)]
pub struct Keyword<'a> {
    /// The two-character key that opens the keyword, held in lowercase, such as `ca`.
    key: Key,
    /// Where the keyword's type subtags lie in the tag.
    span: KeywordSpan<'a>,
}

// Shows the text, where a derive would show the parts it is read through.
impl Debug for Keyword<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "Keyword({:?})", self.as_str())
    }
}

impl fmt::Display for Keyword<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self.as_str(), formatter)
    }
}

impl<'a> Keywords<'a> {
    /// The keywords `split` reads.
    pub(crate) const fn new(split: KeywordSplit<'a>) -> Keywords<'a> {
        Keywords { split }
    }
}

impl<'a> Iterator for Keywords<'a> {
    type Item = Keyword<'a>;

    fn next(&mut self) -> Option<Keyword<'a>> {
        self.split.next().map(Keyword::new)
    }
}

impl FusedIterator for Keywords<'_> {}

// Lists the keywords still to come; a derive would show the grammar's reading of the text.
impl Debug for Keywords<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.debug_list().entries(self.clone()).finish()
    }
}

impl<'a> Keyword<'a> {
    /// The keyword the grammar read as `span`.
    const fn new(span: KeywordSpan<'a>) -> Keyword<'a> {
        Keyword {
            key: Key::from_checked(span.key()),
            span,
        }
    }

    /// The two-character key that opens the keyword, in lowercase whatever its written case, such as `ca` in `ca-islamic-civil`.
    #[must_use]
    pub const fn key(&self) -> Key {
        self.key
    }

    /// The keyword from its key through its last type subtag, as written, such as `ca-islamic-civil`.
    #[must_use]
    pub const fn as_str(&self) -> &'a str {
        self.span.as_str()
    }

    /// The type subtags after the key, in written order, whose order RFC 6067 section 2.1 makes significant; none for a key that stands alone.
    #[must_use]
    pub fn types(&self) -> Subtags<'a, ExtensionSubtag> {
        Subtags::new(self.span.types(), ExtensionSubtag::from_checked)
    }
}

#[cfg(test)]
mod tests {
    use crate::extension::{Keyword, Keywords};
    use alloc::{
        string::{String, ToString},
        vec::Vec,
    };
    use endonym_grammar::{
        extension::parse_unicode_extension,
        tag::{ExtensionSplit, parse_language_tag},
    };

    /// Each keyword of the `-u-` extension of `tag` as its key and its type subtags; empty when `tag` has no such extension.
    fn read(tag: &str) -> anyhow::Result<Vec<(String, Vec<String>)>> {
        let span = parse_unicode_extension(ExtensionSplit::new(tag, &parse_language_tag(tag)?))?;
        Ok(span
            .into_iter()
            .flat_map(|span| Keywords::new(span.keywords()))
            .map(|keyword: Keyword<'_>| (keyword.key().to_string(), keyword.types().map(|subtag| subtag.to_string()).collect()))
            .collect())
    }

    #[test]
    fn each_keyword_has_its_key_and_type_subtags_in_lowercase() -> anyhow::Result<()> {
        assert_eq!(
            read("en-u-CA-Islamic-Civil-kn")?,
            [
                ("ca".to_string(), ["islamic".to_string(), "civil".to_string()].to_vec()),
                ("kn".to_string(), Vec::new())
            ]
        );
        Ok(())
    }

    #[test]
    fn a_repeated_key_is_read_again() -> anyhow::Result<()> {
        let keys: Vec<String> = read("en-u-ca-gregory-ca-buddhist")?.into_iter().map(|(key, _)| key).collect();
        assert_eq!(keys, ["ca", "ca"]);
        Ok(())
    }
}
