//! The `-u-` and `-t-` extensions of a tag, found among its extensions and read with their own grammars when asked.

use crate::{
    extension::{TransformedExtension, TransformedParseError, UnicodeExtension, UnicodeParseError},
    tag::{LanguageTag, NormalTag},
};
use endonym_grammar::extension::{parse_transformed_extension, parse_unicode_extension};

impl<'a> NormalTag<'a> {
    /// The `-u-` extension (RFC 6067), read with the grammar of Unicode Technical Standard #35 section 3.2; `None` when the tag has none.
    ///
    /// The first extension that starts with `u` is read, as [`NormalTag::extension`](crate::tag::NormalTag::extension) finds it.
    ///
    /// ```
    /// use endonym::{extension::UnicodeParseErrorKind, tag::LanguageTag};
    ///
    /// let tag = LanguageTag::parse("de-DE-u-co-phonebk")?;
    /// let normal = tag
    ///     .as_normal()
    ///     .ok_or_else(|| anyhow::anyhow!("{tag} is a normal tag"))?;
    /// let unicode = normal.unicode_extension()?;
    /// assert_eq!(
    ///     unicode.map(|unicode| unicode.as_str()),
    ///     Some("u-co-phonebk")
    /// );
    ///
    /// let broken = LanguageTag::parse("en-u-c1-abc")?;
    /// let normal = broken
    ///     .as_normal()
    ///     .ok_or_else(|| anyhow::anyhow!("{broken} is a normal tag"))?;
    /// let error = normal.unicode_extension().err();
    /// assert_eq!(
    ///     error.map(|error| (error.offset(), error.kind())),
    ///     Some((5, UnicodeParseErrorKind::InvalidKey))
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// A [`UnicodeParseError`] naming the first defect of the extension and its byte offset in the tag when the extension breaks that grammar, as one well-formed under RFC 5646 can.
    pub fn unicode_extension(&self) -> Result<Option<UnicodeExtension<'a>>, UnicodeParseError> {
        parse_unicode_extension(self.extension_split()).map(|span| span.map(UnicodeExtension::new))
    }

    /// The `-t-` extension (RFC 6497), read with the grammar of its section 2.2; `None` when the tag has none.
    ///
    /// The first extension that starts with `t` is read, as [`NormalTag::extension`](crate::tag::NormalTag::extension) finds it.
    ///
    /// ```
    /// use endonym::{extension::TransformedParseErrorKind, tag::LanguageTag};
    ///
    /// let tag = LanguageTag::parse("ja-t-it")?;
    /// let normal = tag
    ///     .as_normal()
    ///     .ok_or_else(|| anyhow::anyhow!("{tag} is a normal tag"))?;
    /// let transformed = normal.transformed_extension()?;
    /// assert_eq!(
    ///     transformed.map(|transformed| transformed.as_str()),
    ///     Some("t-it")
    /// );
    ///
    /// let broken = LanguageTag::parse("ja-t-m0")?;
    /// let normal = broken
    ///     .as_normal()
    ///     .ok_or_else(|| anyhow::anyhow!("{broken} is a normal tag"))?;
    /// let error = normal.transformed_extension().err();
    /// assert_eq!(
    ///     error.map(|error| (error.offset(), error.kind())),
    ///     Some((5, TransformedParseErrorKind::EmptyField))
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// A [`TransformedParseError`] naming the first defect of the extension and its byte offset in the tag when the extension breaks that grammar, as one well-formed under RFC 5646 can.
    pub fn transformed_extension(&self) -> Result<Option<TransformedExtension<'a>>, TransformedParseError> {
        parse_transformed_extension(self.extension_split()).map(|span| span.map(TransformedExtension::new))
    }
}

impl<S: AsRef<str>> LanguageTag<S> {
    /// The `-u-` extension of a normal tag (RFC 6067), as [`NormalTag::unicode_extension`](crate::tag::NormalTag::unicode_extension) reads it; `None` when the tag has none or is not normal.
    ///
    /// ```
    /// use endonym::tag::LanguageTag;
    ///
    /// let tag = LanguageTag::parse("th-TH-u-nu-thai")?;
    /// let key = "nu".parse()?;
    /// let numbers = tag
    ///     .unicode_extension()?
    ///     .and_then(|unicode| unicode.keyword(key));
    /// assert_eq!(
    ///     numbers.and_then(|keyword| keyword.types().next()),
    ///     Some("thai".parse()?)
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// A [`UnicodeParseError`] naming the first defect of the extension and its byte offset in the tag when the extension breaks the grammar of Unicode Technical Standard #35 section 3.2.
    pub fn unicode_extension(&self) -> Result<Option<UnicodeExtension<'_>>, UnicodeParseError> {
        self.as_normal().map_or(Ok(None), |tag| tag.unicode_extension())
    }

    /// The `-t-` extension of a normal tag (RFC 6497), as [`NormalTag::transformed_extension`](crate::tag::NormalTag::transformed_extension) reads it; `None` when the tag has none or is not normal.
    ///
    /// ```
    /// use endonym::tag::LanguageTag;
    ///
    /// let tag = LanguageTag::parse("ja-Kana-t-it")?;
    /// let source = tag
    ///     .transformed_extension()?
    ///     .and_then(|transformed| transformed.source());
    /// assert_eq!(source.map(|source| source.language()), Some("it".parse()?));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// A [`TransformedParseError`] naming the first defect of the extension and its byte offset in the tag when the extension breaks the grammar of RFC 6497 section 2.2.
    pub fn transformed_extension(&self) -> Result<Option<TransformedExtension<'_>>, TransformedParseError> {
        self.as_normal().map_or(Ok(None), |tag| tag.transformed_extension())
    }
}
