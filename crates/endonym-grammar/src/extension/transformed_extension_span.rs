//! Where a `-t-` extension, its source language and its fields lie, as its parse locates them.

use crate::extension::FieldSplit;

/// A `-t-` extension that [`parse_transformed_extension`](crate::extension::parse_transformed_extension) has read, with an optional source language and then its fields (RFC 6497 section 2.2).
///
/// ```
/// use endonym_grammar::{
///     extension::parse_transformed_extension,
///     tag::{ExtensionSplit, parse_language_tag},
/// };
///
/// let tag = "und-Cyrl-t-und-latn-m0-ungegn";
/// let span = parse_transformed_extension(ExtensionSplit::new(tag, &parse_language_tag(tag)?))?;
/// let source = span.and_then(|span| span.source());
/// assert_eq!(
///     source.map(|source| (source.language(), source.script())),
///     Some(("und", Some("latn")))
/// );
/// let separators: Vec<&str> = span
///     .into_iter()
///     .flat_map(|span| span.fields())
///     .map(|field| field.separator())
///     .collect();
/// assert_eq!(separators, ["m0"]);
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TransformedExtensionSpan<'a> {
    /// The extension from its singleton through its last subtag, as written, such as `t-it-m0-ungegn`.
    text: &'a str,
    /// The source language, when the extension starts with one.
    source: Option<SourceSpan<'a>>,
    /// The fields, each subtag led by `-`.
    fields: &'a str,
}

/// The source language of a `-t-` extension, `lang` (RFC 6497 section 2.2). It is a language subtag, then an optional script, an optional region and variants, each read by the subtag productions of RFC 5646 section 2.1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SourceSpan<'a> {
    /// The source language from its language subtag through its last variant, as written, such as `und-latn`.
    text: &'a str,
    /// The language subtag that opens the source, as written, such as `und`.
    language: &'a str,
    /// The script subtag as written, without the `-` before it; `None` when the source names no script.
    script: Option<&'a str>,
    /// The region subtag as written, without the `-` before it; `None` when the source names no region.
    region: Option<&'a str>,
    /// The variant subtags, each led by `-`.
    variants: &'a str,
}

impl<'a> TransformedExtensionSpan<'a> {
    /// The extension `text`, read as `source` followed by `fields`.
    pub(crate) const fn new(text: &'a str, source: Option<SourceSpan<'a>>, fields: &'a str) -> TransformedExtensionSpan<'a> {
        TransformedExtensionSpan { text, source, fields }
    }

    /// The extension from its singleton through its last subtag, as written, such as `t-it-m0-ungegn`.
    #[must_use]
    pub const fn as_str(&self) -> &'a str {
        self.text
    }

    /// The source language; `None` when the extension has fields only.
    #[must_use]
    pub const fn source(&self) -> Option<SourceSpan<'a>> {
        self.source
    }

    /// The fields in written order, each separator once.
    #[must_use]
    pub fn fields(&self) -> FieldSplit<'a> {
        FieldSplit::new(self.fields)
    }
}

impl<'a> SourceSpan<'a> {
    /// The source language `text` and its parts.
    pub(crate) const fn new(text: &'a str, language: &'a str, script: Option<&'a str>, region: Option<&'a str>, variants: &'a str) -> SourceSpan<'a> {
        SourceSpan {
            text,
            language,
            script,
            region,
            variants,
        }
    }

    /// The source language from its language subtag through its last variant, as written, such as `und-latn`.
    #[must_use]
    pub const fn as_str(&self) -> &'a str {
        self.text
    }

    /// The language subtag that opens the source, as written, such as `und` in `und-latn`.
    #[must_use]
    pub const fn language(&self) -> &'a str {
        self.language
    }

    /// The script subtag, as written; `None` when there is none.
    #[must_use]
    pub const fn script(&self) -> Option<&'a str> {
        self.script
    }

    /// The region subtag, as written; `None` when there is none.
    #[must_use]
    pub const fn region(&self) -> Option<&'a str> {
        self.region
    }

    /// The variant subtags, each led by `-`; empty when there are none.
    #[must_use]
    pub const fn variants(&self) -> &'a str {
        self.variants
    }
}
