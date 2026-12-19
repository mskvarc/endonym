//! The source language of a `-t-` extension.

use crate::subtag::{Language, Region, Script, Subtags, Variant};
use core::fmt;
use endonym_grammar::extension::SourceSpan;

/// The language that transformed content comes from, which starts a `-t-` extension (RFC 6497 section 2.2), read through its components.
///
/// It is a language subtag followed by an optional script, an optional region and variants, as in the tag `ja-t-it` (Japanese transformed from Italian) or `und-Cyrl-t-und-latn` (transformed from Latin script). Its text keeps the case written in the tag, though RFC 6497 section 2.3 makes lowercase canonical inside the extension; each component accessor returns its subtag in the case RFC 5646 section 2.1.1 recommends.
///
/// ```
/// use endonym::tag::LanguageTag;
///
/// let tag = LanguageTag::parse("ru-Latn-t-en-gb-h0-hybrid")?;
/// let source = tag
///     .transformed_extension()?
///     .and_then(|transformed| transformed.source())
///     .ok_or_else(|| anyhow::anyhow!("{tag} has a source language"))?;
/// assert_eq!(source.as_str(), "en-gb");
/// assert_eq!(source.language(), "en");
/// assert_eq!(source.region(), Some("GB".parse()?));
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Copy)]
pub struct SourceTag<'a> {
    /// The source language from its language subtag through its last variant, in the case written in the tag.
    text: &'a str,
    /// The language subtag that opens the source, held in lowercase, such as `en` or `und`.
    language: Language,
    /// The script subtag held in titlecase; `None` when the source names no script.
    script: Option<Script>,
    /// The region subtag held in uppercase; `None` when the source names no region.
    region: Option<Region>,
    /// The variant subtags, each led by `-`.
    variants: &'a str,
}

// Shows the text, where a derive would show the parts it is read through.
impl fmt::Debug for SourceTag<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "SourceTag({:?})", self.as_str())
    }
}

impl fmt::Display for SourceTag<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self.as_str(), formatter)
    }
}

impl<'a> SourceTag<'a> {
    /// The source language the grammar read as `span`.
    pub(crate) fn new(span: SourceSpan<'a>) -> SourceTag<'a> {
        SourceTag {
            text: span.as_str(),
            language: Language::from_checked(span.language()),
            script: span.script().map(Script::from_checked),
            region: span.region().map(Region::from_checked),
            variants: span.variants(),
        }
    }

    /// The source language from its language subtag through its last variant, as written, such as `und-latn`.
    #[must_use]
    pub const fn as_str(&self) -> &'a str {
        self.text
    }

    /// The language subtag that opens the source, in lowercase whatever its written case, such as `en` in `ja-t-EN-gb`.
    #[must_use]
    pub const fn language(&self) -> Language {
        self.language
    }

    /// The script subtag; `None` when the source has none.
    #[must_use]
    pub const fn script(&self) -> Option<Script> {
        self.script
    }

    /// The region subtag; `None` when the source has none.
    #[must_use]
    pub const fn region(&self) -> Option<Region> {
        self.region
    }

    /// The variant subtags, in written order.
    #[must_use]
    pub fn variants(&self) -> Subtags<'a, Variant> {
        Subtags::new(self.variants, Variant::from_checked)
    }
}

#[cfg(test)]
mod tests {
    use crate::extension::SourceTag;
    use alloc::{string::ToString, vec::Vec};
    use endonym_grammar::{
        extension::parse_transformed_extension,
        tag::{ExtensionSplit, parse_language_tag},
    };

    #[test]
    fn each_component_is_held_in_the_case_rfc_5646_recommends() -> anyhow::Result<()> {
        let tag = "en-t-UND-latn-ch-1996-Fonipa-m0-ipa";
        let span = parse_transformed_extension(ExtensionSplit::new(tag, &parse_language_tag(tag)?))?;
        let source = span
            .and_then(|span| span.source())
            .map(SourceTag::new)
            .ok_or_else(|| anyhow::anyhow!("no source language"))?;
        assert_eq!(source.as_str(), "UND-latn-ch-1996-Fonipa");
        assert_eq!(source.language().as_str(), "und");
        assert_eq!(source.script().map(|script| script.to_string()).as_deref(), Some("Latn"));
        assert_eq!(source.region().map(|region| region.to_string()).as_deref(), Some("CH"));
        assert_eq!(source.variants().map(|variant| variant.to_string()).collect::<Vec<_>>(), ["1996", "fonipa"]);
        Ok(())
    }
}
