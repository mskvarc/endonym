//! The view of a normal tag through its components.

use crate::{
    subtag::{Extlang, Language, Region, Script, Singleton, Subtags, Variant},
    tag::{Extension, Extensions, PrivateUse},
};
use core::fmt;
use endonym_grammar::tag::{ExtensionSplit, Layout};

/// A normal tag, a `langtag` of RFC 5646 section 2.1, read through its components.
///
/// The view borrows the tag's text; [`LanguageTag::as_normal`](crate::tag::LanguageTag::as_normal) and [`LanguageTag::into_normal`](crate::tag::LanguageTag::into_normal) give it.
///
/// ```
/// use endonym::tag::LanguageTag;
///
/// let tag = LanguageTag::parse("zh-cmn-Hans-CN")?;
/// let normal = tag
///     .as_normal()
///     .ok_or_else(|| anyhow::anyhow!("{tag} is a normal tag"))?;
/// assert_eq!(normal.language(), "zh");
/// assert!(normal.extlangs().eq(["cmn"]));
/// assert!(normal.script().is_some_and(|script| script == "Hans"));
/// assert!(normal.region().is_some_and(|region| region == "CN"));
/// assert_eq!(normal.variants().len(), 0);
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Copy)]
pub struct NormalTag<'a> {
    /// The primary language subtag that opens the tag, held in lowercase.
    language: Language,
    /// The extended language subtags, each led by `-`.
    extlangs: &'a str,
    /// The script subtag held in titlecase; `None` when the tag names no script.
    script: Option<Script>,
    /// The region subtag held in uppercase; `None` when the tag names no region.
    region: Option<Region>,
    /// The variant subtags, each led by `-`.
    variants: &'a str,
    /// The whole tag, from which the extensions are read so that each reports its offset in the tag.
    text: &'a str,
    /// Where the components of the tag lie.
    layout: Layout,
    /// The section from `x` to the end of the tag; `None` when the tag closes without one.
    private_use: Option<PrivateUse<'a>>,
}

// Shows the text, where a derive would show the parts it is read through.
impl fmt::Debug for NormalTag<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "NormalTag({:?})", self.text)
    }
}

impl fmt::Display for NormalTag<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self.text, formatter)
    }
}

impl<'a> NormalTag<'a> {
    /// The normal tag `text`, whose components `layout` locates; `None` when a component does not lie on character boundaries of `text`, which a layout parsed from `text` never does.
    pub(crate) fn new(text: &'a str, layout: &Layout) -> Option<NormalTag<'a>> {
        let private_use = match text.get(layout.extensions().end..)?.strip_prefix('-') {
            Some(section) => Some(PrivateUse::new(section)?),
            None => None,
        };
        Some(NormalTag {
            language: Language::from_checked(text.get(layout.language())?),
            extlangs: text.get(layout.extlangs())?,
            script: text.get(layout.script())?.strip_prefix('-').map(Script::from_checked),
            region: text.get(layout.region())?.strip_prefix('-').map(Region::from_checked),
            variants: text.get(layout.variants())?,
            text,
            layout: *layout,
            private_use,
        })
    }

    /// The primary language subtag (RFC 5646 section 2.2.1).
    #[must_use]
    pub const fn language(&self) -> Language {
        self.language
    }

    /// The extended language subtags (RFC 5646 section 2.2.2), in written order; at most three, the second and third in positions that section reserves.
    #[must_use]
    pub fn extlangs(&self) -> Subtags<'a, Extlang> {
        Subtags::new(self.extlangs, Extlang::from_checked)
    }

    /// The script subtag (RFC 5646 section 2.2.3); `None` when the tag has none.
    #[must_use]
    pub const fn script(&self) -> Option<Script> {
        self.script
    }

    /// The region subtag (RFC 5646 section 2.2.4); `None` when the tag has none.
    #[must_use]
    pub const fn region(&self) -> Option<Region> {
        self.region
    }

    /// The variant subtags (RFC 5646 section 2.2.5), in written order.
    #[must_use]
    pub fn variants(&self) -> Subtags<'a, Variant> {
        Subtags::new(self.variants, Variant::from_checked)
    }

    /// The extensions (RFC 5646 section 2.2.6), in written order.
    #[must_use]
    pub fn extensions(&self) -> Extensions<'a> {
        Extensions::new(self.extension_split())
    }

    /// The first extension that starts with `singleton`, compared regardless of case; `None` when no extension does.
    ///
    /// ```
    /// use endonym::{subtag::Singleton, tag::LanguageTag};
    ///
    /// let tag = LanguageTag::parse("en-A-bbb")?;
    /// let singleton: Singleton = "a".parse()?;
    /// let extension = tag.as_normal().and_then(|tag| tag.extension(singleton));
    /// assert_eq!(extension.map(|extension| extension.as_str()), Some("A-bbb"));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn extension(&self, singleton: Singleton) -> Option<Extension<'a>> {
        self.extensions().find(|extension| extension.singleton() == singleton)
    }

    /// The private use section (RFC 5646 section 2.2.7); `None` when the tag has none.
    #[must_use]
    pub const fn private_use(&self) -> Option<PrivateUse<'a>> {
        self.private_use
    }

    /// The grammar's reading of the extensions, which reports offsets in the tag.
    pub(crate) fn extension_split(&self) -> ExtensionSplit<'a> {
        ExtensionSplit::new(self.text, &self.layout)
    }
}

#[cfg(test)]
mod tests {
    use crate::tag::{LanguageTag, NormalTag, ParseError};
    use alloc::vec::Vec;
    use endonym_grammar::tag::parse_language_tag;

    #[test]
    fn every_component_of_a_full_tag_is_located() -> anyhow::Result<()> {
        let tag = LanguageTag::<&str>::try_from("zh-cmn-Hant-TW-pinyin-u-ca-chinese-x-a")?;
        let normal = tag.as_normal().ok_or_else(|| anyhow::anyhow!("{tag} is a normal tag"))?;
        assert_eq!(normal.language(), "zh");
        assert!(normal.extlangs().eq(["cmn"]));
        assert!(normal.script().is_some_and(|script| script == "Hant"));
        assert!(normal.region().is_some_and(|region| region == "TW"));
        assert!(normal.variants().eq(["pinyin"]));
        assert_eq!(normal.extensions().map(|extension| extension.as_str()).collect::<Vec<_>>(), ["u-ca-chinese"]);
        assert_eq!(normal.private_use().map(|private_use| private_use.as_str()), Some("x-a"));
        Ok(())
    }

    #[test]
    fn a_layout_off_the_character_boundaries_of_the_text_makes_no_view() -> Result<(), ParseError> {
        let layout = parse_language_tag("ab-cd")?;
        assert!(NormalTag::new("a\u{e9}-cd", &layout).is_none());
        Ok(())
    }
}
