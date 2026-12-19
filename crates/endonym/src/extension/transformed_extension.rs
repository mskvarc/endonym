//! The `-t-` extension of a tag.

use crate::extension::{Field, FieldSeparator, Fields, SourceTag};
use core::fmt;
use endonym_grammar::extension::TransformedExtensionSpan;

/// The `-t-` extension of a tag, which marks content transformed from another language (RFC 6497). It holds an optional source language, then fields.
///
/// ```
/// use endonym::tag::LanguageTag;
///
/// let tag = LanguageTag::parse("und-Cyrl-t-und-latn-m0-ungegn")?;
/// let transformed = tag
///     .transformed_extension()?
///     .ok_or_else(|| anyhow::anyhow!("{tag} has a -t- extension"))?;
/// let source = transformed.source();
/// assert_eq!(source.map(|source| source.language()), Some("und".parse()?));
/// assert_eq!(
///     source.and_then(|source| source.script()),
///     Some("Latn".parse()?)
/// );
/// assert_eq!(transformed.fields().count(), 1);
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Copy)]
pub struct TransformedExtension<'a> {
    /// The source language, read through its components.
    source: Option<SourceTag<'a>>,
    /// Where the extension and its fields lie in the tag.
    span: TransformedExtensionSpan<'a>,
}

// Shows the text, where a derive would show the parts it is read through.
impl fmt::Debug for TransformedExtension<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "TransformedExtension({:?})", self.as_str())
    }
}

impl fmt::Display for TransformedExtension<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self.as_str(), formatter)
    }
}

impl<'a> TransformedExtension<'a> {
    /// The extension the grammar read as `span`.
    pub(crate) fn new(span: TransformedExtensionSpan<'a>) -> TransformedExtension<'a> {
        TransformedExtension {
            source: span.source().map(SourceTag::new),
            span,
        }
    }

    /// The extension from its singleton through its last subtag, as written, such as `t-und-latn-m0-ungegn`.
    #[must_use]
    pub const fn as_str(&self) -> &'a str {
        self.span.as_str()
    }

    /// The language the content was transformed from; `None` when the extension has fields only, which RFC 6497 section 2.2 allows.
    #[must_use]
    pub const fn source(&self) -> Option<SourceTag<'a>> {
        self.source
    }

    /// The fields, in written order, each separator once.
    #[must_use]
    pub fn fields(&self) -> Fields<'a> {
        Fields::new(self.span.fields())
    }

    /// The field whose separator is `separator`, compared regardless of case; `None` when no field has it. A separator occurs at most once (RFC 6497 section 2.2).
    ///
    /// ```
    /// use endonym::tag::LanguageTag;
    ///
    /// let tag = LanguageTag::parse("ja-t-it-m0-xxx-v21a-2007-h0-hybrid")?;
    /// let separator = "H0".parse()?;
    /// let hybrid = tag
    ///     .transformed_extension()?
    ///     .and_then(|transformed| transformed.field(separator));
    /// assert_eq!(hybrid.map(|field| field.as_str()), Some("h0-hybrid"));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn field(&self, separator: FieldSeparator) -> Option<Field<'a>> {
        self.fields().find(|field| field.separator() == separator)
    }
}

#[cfg(test)]
mod tests {
    use crate::extension::TransformedExtension;
    use endonym_grammar::{
        extension::parse_transformed_extension,
        tag::{ExtensionSplit, parse_language_tag},
    };

    /// The `-t-` extension of `tag`; an error when `tag` is refused or has no such extension.
    fn transformed(tag: &str) -> anyhow::Result<TransformedExtension<'_>> {
        let span = parse_transformed_extension(ExtensionSplit::new(tag, &parse_language_tag(tag)?))?;
        span.map(TransformedExtension::new)
            .ok_or_else(|| anyhow::anyhow!("no -t- extension in {tag:?}"))
    }

    #[test]
    fn a_source_language_is_read_through_its_components() -> anyhow::Result<()> {
        let transformed = transformed("en-t-it-m0-ungegn")?;
        assert_eq!(transformed.as_str(), "t-it-m0-ungegn");
        assert_eq!(transformed.source().map(|source| source.language()), Some("it".parse()?));
        assert_eq!(transformed.fields().count(), 1);
        Ok(())
    }

    #[test]
    fn fields_without_a_source_language_have_none() -> anyhow::Result<()> {
        let transformed = transformed("en-t-k0-chromeos")?;
        assert!(transformed.source().is_none());
        assert_eq!(transformed.fields().count(), 1);
        Ok(())
    }
}
