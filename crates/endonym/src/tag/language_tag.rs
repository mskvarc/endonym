//! The language tag, which holds its text and the layout parsed from it.

use crate::{
    subtag::{Extlang, Language, Region, Script, Singleton, Subtags, Variant},
    tag::{Extension, Extensions, Grandfathered, NormalTag, ParseError, PrivateUse, Rejected, SubtagUniqueness, TagKind, TagText},
};
use alloc::string::String;
use core::{fmt, ops::Range, str::FromStr};
use endonym_grammar::tag::{ExtensionSplit, Layout, parse_language_tag};

/// A well-formed language tag (RFC 5646 section 2.2.9), held as its text in the storage `S` with where each of its components lies, found by the parse.
///
/// The text keeps the case it was written in; [`Display`](core::fmt::Display), [`Debug`](core::fmt::Debug) and [`LanguageTag::as_str`] show it unchanged. Equality, ordering and hashing ignore case, as RFC 5646 section 2.1.1 requires, and hold across storages and with [`TagKey`](crate::tag::TagKey), the key that maps keyed by tags are searched with.
///
/// The default storage, [`TagText`], keeps a tag of up to 23 bytes inline and clones without allocating; `LanguageTag<&str>` borrows the text it was parsed from, and any storage that is [`AsRef<str>`] works. A storage must return the same text every time; one that does not gives unspecified answers, though never a panic.
///
/// ```
/// use endonym::tag::LanguageTag;
///
/// let tag: LanguageTag = "SR-latn-rs".parse()?;
/// assert!(tag.language().is_some_and(|language| language == "sr"));
/// assert!(tag.script().is_some_and(|script| script == "Latn"));
/// assert!(tag.region().is_some_and(|region| region == "RS"));
/// assert_eq!(tag, "sr-Latn-RS");
/// assert_eq!(String::from(tag), "SR-latn-rs");
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// Each storage has its constructor. `try_from` borrows a `&str` and fails with a [`ParseError`], which holds no text, so `?` passes it to any error type; `try_from` takes a `String` into the default storage and [`parse`](LanguageTag::parse) any storage, and both return the refused text in a [`Rejected`].
///
/// ```
/// use endonym::{subtag::Region, tag::LanguageTag};
///
/// fn region_of(text: &str) -> anyhow::Result<Option<Region>> {
///     let tag = LanguageTag::try_from(text)?;
///     Ok(tag.region())
/// }
/// assert_eq!(region_of("de-CH-1901")?, Some("CH".parse()?));
///
/// let owned = LanguageTag::try_from(String::from("en-GB"))?;
/// let refused = LanguageTag::try_from(String::from("en_GB")).err();
/// assert_eq!(
///     refused.map(|rejected| rejected.into_input()),
///     Some(String::from("en_GB"))
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Copy)]
pub struct LanguageTag<S = TagText> {
    /// The tag as written.
    text: S,
    /// Where the components of the text lie, parsed from it.
    layout: Layout,
}

// Shows the text as written, as `str` shows it, where a derive would show the storage and the layout.
impl<S: AsRef<str>> fmt::Debug for LanguageTag<S> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_str(), formatter)
    }
}

impl<S: AsRef<str>> fmt::Display for LanguageTag<S> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self.as_str(), formatter)
    }
}

impl<S> LanguageTag<S> {
    /// The tag `text` with the layout parsed from it.
    pub(crate) const fn from_parts(text: S, layout: Layout) -> LanguageTag<S> {
        LanguageTag { text, layout }
    }

    /// The layout parsed from the text.
    pub(crate) const fn layout(&self) -> Layout {
        self.layout
    }

    /// The storage holding the text, as written.
    ///
    /// For a tag that borrows its text, `LanguageTag<&'a str>`, this is the text with the lifetime `'a`, which [`as_str`](LanguageTag::as_str) cannot give, since it borrows the tag.
    #[must_use]
    pub fn into_inner(self) -> S {
        self.text
    }

    /// The tag with its text converted into the storage `T`, keeping the layout, so the text is not parsed again.
    ///
    /// `T::from` must keep the text, as the conversions between the standard string types do. A tag whose text it changed gives unspecified answers, though never a panic.
    ///
    /// A tag in a [`Cow`](alloc::borrow::Cow) that may borrow becomes one that borrows nothing through `String`.
    ///
    /// ```
    /// use endonym::tag::LanguageTag;
    /// use std::borrow::Cow;
    ///
    /// fn into_owned(tag: LanguageTag<Cow<'_, str>>) -> LanguageTag<Cow<'static, str>> {
    ///     tag.into_storage::<String>().into_storage()
    /// }
    /// let tag = into_owned(LanguageTag::parse(Cow::from("de-CH"))?);
    /// assert!(tag.region().is_some_and(|region| region == "CH"));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn into_storage<T: From<S> + AsRef<str>>(self) -> LanguageTag<T> {
        LanguageTag {
            text: T::from(self.text),
            layout: self.layout,
        }
    }

    /// Which alternative of the `Language-Tag` production of RFC 5646 section 2.1 the tag matches.
    #[must_use]
    pub const fn kind(&self) -> TagKind {
        self.layout.kind()
    }

    /// The grandfathered tag (RFC 5646 section 2.2.8) this tag is; `None` for a normal or private use tag.
    ///
    /// ```
    /// use endonym::tag::{Grandfathered, LanguageTag};
    ///
    /// assert_eq!(
    ///     LanguageTag::parse("i-klingon")?.as_grandfathered(),
    ///     Some(Grandfathered::IKlingon)
    /// );
    /// assert_eq!(LanguageTag::parse("tlh")?.as_grandfathered(), None);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn as_grandfathered(&self) -> Option<Grandfathered> {
        match self.layout.kind() {
            TagKind::Grandfathered(tag) => Some(tag),
            TagKind::Normal | TagKind::PrivateUse => None,
        }
    }

    /// Whether a variant or a singleton repeats (RFC 5646 sections 2.2.5 and 2.2.6), known from the parse without reading the text again.
    #[must_use]
    pub const fn uniqueness(&self) -> SubtagUniqueness {
        self.layout.uniqueness()
    }
}

impl<S: AsRef<str>> LanguageTag<S> {
    /// Parses `text` as a language tag. It accepts exactly the well-formed tags of RFC 5646 section 2.2.9, in any case, of up to [`MAX_LENGTH`](crate::tag::MAX_LENGTH) bytes, where RFC 5646 sets no limit.
    ///
    /// A tag that repeats a variant or a singleton, or has a second or third extended language subtag, is well-formed and accepted; [`LanguageTag::check_structure`] reports it.
    ///
    /// ```
    /// use endonym::tag::LanguageTag;
    ///
    /// let tag = LanguageTag::parse(String::from("en-GB"))?;
    /// assert!(tag.region().is_some_and(|region| region == "GB"));
    /// let text: String = tag.into_inner();
    ///
    /// let rejected = LanguageTag::parse(String::from("en_GB")).err();
    /// assert_eq!(
    ///     rejected.map(|rejected| rejected.into_input()),
    ///     Some(String::from("en_GB"))
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// A [`Rejected`] that returns `text` with the [`ParseError`] naming its first defect when `text` is not a well-formed tag or is longer than [`MAX_LENGTH`](crate::tag::MAX_LENGTH) bytes.
    pub fn parse(text: S) -> Result<LanguageTag<S>, Rejected<S>> {
        match parse_language_tag(text.as_ref()) {
            Ok(layout) => Ok(LanguageTag { text, layout }),
            Err(error) => Err(Rejected::new(text, error)),
        }
    }

    /// The tag as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.text.as_ref()
    }

    /// The tag borrowing this one's text.
    #[must_use]
    pub fn as_borrowed(&self) -> LanguageTag<&str> {
        LanguageTag {
            text: self.as_str(),
            layout: self.layout,
        }
    }

    /// The tag with its text copied into the default storage.
    #[must_use]
    pub fn to_owned_tag(&self) -> LanguageTag {
        LanguageTag {
            text: TagText::from(self.as_str()),
            layout: self.layout,
        }
    }

    /// The tag read through its components when it is a normal tag; `None` for a private use or grandfathered tag.
    ///
    /// The view borrows the tag; [`into_normal`](LanguageTag::into_normal) gives one that borrows the text of a `LanguageTag<&str>`.
    #[must_use]
    pub fn as_normal(&self) -> Option<NormalTag<'_>> {
        self.as_borrowed().into_normal()
    }

    /// The primary language subtag of a normal tag; `None` for a private use or grandfathered tag.
    #[must_use]
    pub fn language(&self) -> Option<Language> {
        self.normal_component(self.layout.language()).map(Language::from_checked)
    }

    /// The extended language subtags of a normal tag (RFC 5646 section 2.2.2), in written order; none for a private use or grandfathered tag.
    #[must_use]
    pub fn extlangs(&self) -> Subtags<'_, Extlang> {
        Subtags::new(self.normal_component(self.layout.extlangs()).unwrap_or_default(), Extlang::from_checked)
    }

    /// The script subtag of a normal tag; `None` when the tag has none or is not normal.
    #[must_use]
    pub fn script(&self) -> Option<Script> {
        self.normal_component(self.layout.script())?.strip_prefix('-').map(Script::from_checked)
    }

    /// The region subtag of a normal tag; `None` when the tag has none or is not normal.
    #[must_use]
    pub fn region(&self) -> Option<Region> {
        self.normal_component(self.layout.region())?.strip_prefix('-').map(Region::from_checked)
    }

    /// The variant subtags of a normal tag (RFC 5646 section 2.2.5), in written order; none for a private use or grandfathered tag.
    #[must_use]
    pub fn variants(&self) -> Subtags<'_, Variant> {
        Subtags::new(self.normal_component(self.layout.variants()).unwrap_or_default(), Variant::from_checked)
    }

    /// The extensions of a normal tag (RFC 5646 section 2.2.6), in written order; none for a private use or grandfathered tag.
    #[must_use]
    pub fn extensions(&self) -> Extensions<'_> {
        Extensions::new(ExtensionSplit::new(self.as_str(), &self.layout))
    }

    /// The extension that starts with `singleton`, compared regardless of case, of a normal tag; `None` when the tag has none or is not normal.
    ///
    /// ```
    /// use endonym::tag::LanguageTag;
    ///
    /// let tag = LanguageTag::parse("de-DE-u-co-phonebk")?;
    /// let extension = tag.extension("U".parse()?);
    /// assert_eq!(
    ///     extension.map(|extension| extension.as_str()),
    ///     Some("u-co-phonebk")
    /// );
    /// assert!(tag.extension("t".parse()?).is_none());
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn extension(&self, singleton: Singleton) -> Option<Extension<'_>> {
        self.extensions().find(|extension| extension.singleton() == singleton)
    }

    /// The private use section, which closes a normal tag or makes up the whole of a private use tag; `None` when there is none.
    #[must_use]
    pub fn private_use(&self) -> Option<PrivateUse<'_>> {
        self.as_borrowed().into_private_use()
    }

    /// The component of a normal tag that `span` of its layout locates, its leading `-` included; `None` for a tag of another kind.
    fn normal_component(&self, span: Range<usize>) -> Option<&str> {
        match self.layout.kind() {
            TagKind::Normal => self.as_str().get(span),
            TagKind::PrivateUse | TagKind::Grandfathered(_) => None,
        }
    }
}

impl<'a> LanguageTag<&'a str> {
    /// The tag read through its components when it is a normal tag, borrowing the text this tag borrows, so the view lives as long as the text; `None` for a private use or grandfathered tag.
    ///
    /// ```
    /// use endonym::tag::{LanguageTag, NormalTag};
    ///
    /// fn normal(text: &str) -> anyhow::Result<Option<NormalTag<'_>>> {
    ///     Ok(LanguageTag::try_from(text)?.into_normal())
    /// }
    /// assert!(normal("zh-Hant")?.is_some_and(|tag| tag.language() == "zh"));
    /// assert!(normal("i-klingon")?.is_none());
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn into_normal(self) -> Option<NormalTag<'a>> {
        match self.layout.kind() {
            TagKind::Normal => NormalTag::new(self.text, &self.layout),
            TagKind::PrivateUse | TagKind::Grandfathered(_) => None,
        }
    }

    /// The private use section, which closes a normal tag or makes up the whole of a private use tag, borrowing the text this tag borrows so the view lives as long as the text; `None` when there is none.
    ///
    /// ```
    /// use endonym::tag::{LanguageTag, PrivateUse};
    ///
    /// fn private_use(text: &str) -> anyhow::Result<Option<PrivateUse<'_>>> {
    ///     Ok(LanguageTag::try_from(text)?.into_private_use())
    /// }
    /// assert!(private_use("de-CH-x-phonebk")?.is_some_and(|section| section.as_str() == "x-phonebk"));
    /// assert!(private_use("x-whatever")?.is_some_and(|section| section.as_str() == "x-whatever"));
    /// assert!(private_use("de-CH")?.is_none());
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn into_private_use(self) -> Option<PrivateUse<'a>> {
        match self.layout.kind() {
            TagKind::Normal => self.into_normal()?.private_use(),
            TagKind::PrivateUse => PrivateUse::new(self.text),
            TagKind::Grandfathered(_) => None,
        }
    }
}

// Parses through the grammar; a derived `FromStr` would only forward the text to a field.
impl FromStr for LanguageTag {
    type Err = ParseError;

    /// Parses `text` as a language tag and copies it into the default storage.
    ///
    /// # Errors
    ///
    /// The [`ParseError`] naming the first defect of `text` when it is not a well-formed tag or is longer than [`MAX_LENGTH`](crate::tag::MAX_LENGTH) bytes.
    #[inline]
    fn from_str(text: &str) -> Result<LanguageTag, ParseError> {
        parse_language_tag(text).map(|layout| LanguageTag {
            text: TagText::from(text),
            layout,
        })
    }
}

impl TryFrom<String> for LanguageTag {
    type Error = Rejected<String>;

    /// Parses `text` as a language tag and moves it into the default storage.
    ///
    /// # Errors
    ///
    /// A [`Rejected`] that returns `text` with the [`ParseError`] naming its first defect when it is not a well-formed tag or is longer than [`MAX_LENGTH`](crate::tag::MAX_LENGTH) bytes.
    fn try_from(text: String) -> Result<LanguageTag, Rejected<String>> {
        match parse_language_tag(&text) {
            Ok(layout) => Ok(LanguageTag {
                text: TagText::from(text),
                layout,
            }),
            Err(error) => Err(Rejected::new(text, error)),
        }
    }
}

// A derived conversion would need the layout to convert too; the text alone becomes the `String`.
impl<S: Into<String>> From<LanguageTag<S>> for String {
    /// The text of the tag, as written.
    fn from(tag: LanguageTag<S>) -> String {
        tag.text.into()
    }
}

impl<'a> TryFrom<&'a str> for LanguageTag<&'a str> {
    type Error = ParseError;

    /// Parses `text` as a language tag that borrows it.
    ///
    /// # Errors
    ///
    /// The [`ParseError`] naming the first defect of `text` when it is not a well-formed tag or is longer than [`MAX_LENGTH`](crate::tag::MAX_LENGTH) bytes.
    #[inline]
    fn try_from(text: &'a str) -> Result<LanguageTag<&'a str>, ParseError> {
        parse_language_tag(text).map(|layout| LanguageTag { text, layout })
    }
}

#[cfg(test)]
mod tests {
    use crate::tag::{LanguageTag, ParseError, ParseErrorKind, Rejected, TagKind};
    use alloc::{borrow::Cow, format, string::String, sync::Arc, vec::Vec};

    #[test]
    fn display_and_debug_show_the_tag_as_written() -> Result<(), ParseError> {
        let tag: LanguageTag = "EN-latn".parse()?;
        assert_eq!(format!("{tag}"), "EN-latn");
        assert_eq!(format!("{tag:?}"), "\"EN-latn\"");
        assert_eq!(format!("{tag:>9}|{tag:<9}|"), "  EN-latn|EN-latn  |");
        Ok(())
    }

    #[test]
    fn a_tag_converts_between_storages_keeping_its_text_and_layout() -> Result<(), ParseError> {
        let owned: LanguageTag<String> = LanguageTag::parse(String::from("zh-Hant-TW")).map_err(|rejected| rejected.error())?;
        let borrowed = owned.as_borrowed();
        assert_eq!(borrowed.as_str(), "zh-Hant-TW");
        assert_eq!(borrowed.to_owned_tag().script(), owned.script());
        assert_eq!(LanguageTag::<&str>::try_from("zh-Hant-TW")?.as_str(), "zh-Hant-TW");
        assert_eq!(
            LanguageTag::try_from(String::from("zh-Hant-TW")).map_err(|rejected| rejected.error())?.as_str(),
            "zh-Hant-TW"
        );
        Ok(())
    }

    #[test]
    fn a_tag_moved_into_another_storage_keeps_its_text_and_layout() -> Result<(), ParseError> {
        for text in ["zh-cmn-Hant-TW-pinyin-u-ca-chinese-x-a", "de-DE-1901-1901", "x-whatever", "i-klingon"] {
            let tag = LanguageTag::<&str>::try_from(text)?;
            let string: LanguageTag<String> = tag.into_storage();
            assert_eq!((string.as_str(), string.layout()), (text, tag.layout()));
            let shared: LanguageTag<Arc<str>> = string.into_storage();
            assert_eq!((shared.as_str(), shared.layout()), (text, tag.layout()));
        }
        Ok(())
    }

    #[test]
    fn a_tag_in_a_borrowing_cow_outlives_its_text_once_moved_through_a_string() -> Result<(), ParseError> {
        let detached: LanguageTag<Cow<'static, str>> = {
            let text = String::from("SR-latn-rs");
            let tag = LanguageTag::parse(Cow::from(text.as_str())).map_err(|rejected| rejected.error())?;
            tag.into_storage::<String>().into_storage()
        };
        assert_eq!(detached.as_str(), "SR-latn-rs");
        assert!(detached.script().is_some_and(|script| script == "Latn"));
        assert!(detached.region().is_some_and(|region| region == "RS"));
        Ok(())
    }

    #[test]
    fn each_conversion_from_text_refuses_a_malformed_tag() {
        assert_eq!(
            "en_US".parse::<LanguageTag>().map_err(|error| error.kind()).err(),
            Some(ParseErrorKind::InvalidCharacter('_'))
        );
        assert_eq!(
            LanguageTag::<&str>::try_from("en-").map_err(|error| (error.offset(), error.kind())),
            Err((3, ParseErrorKind::EmptySubtag))
        );
        assert_eq!("".parse::<LanguageTag>().map_err(|error| error.kind()), Err(ParseErrorKind::Empty));
        assert_eq!(
            LanguageTag::try_from(String::from("en_US")).err().map(Rejected::into_input),
            Some(String::from("en_US"))
        );
    }

    #[test]
    fn a_private_use_tag_has_no_components_but_its_private_use_section() -> Result<(), ParseError> {
        let tag = LanguageTag::<&str>::try_from("x-whatever")?;
        assert_eq!(tag.kind(), TagKind::PrivateUse);
        assert!(tag.as_normal().is_none());
        assert_eq!(tag.language(), None);
        assert_eq!(tag.private_use().map(|private_use| private_use.as_str()), Some("x-whatever"));
        Ok(())
    }

    #[test]
    fn every_component_reads_from_the_tag_and_a_tag_of_another_kind_has_none() -> Result<(), ParseError> {
        let tag: LanguageTag = "zh-cmn-Hant-TW-pinyin-u-ca-chinese-x-a".parse()?;
        assert!(tag.extlangs().eq(["cmn"]));
        assert!(tag.variants().eq(["pinyin"]));
        assert_eq!(tag.extensions().map(|extension| extension.as_str()).collect::<Vec<_>>(), ["u-ca-chinese"]);
        for other in ["x-whatever", "i-klingon"] {
            let tag: LanguageTag = other.parse()?;
            assert_eq!((tag.extlangs().len(), tag.variants().len(), tag.extensions().count()), (0, 0, 0), "{other}");
        }
        Ok(())
    }

    #[test]
    fn a_tag_and_text_compare_regardless_of_case_from_either_side() -> Result<(), ParseError> {
        let tag: LanguageTag = "en-GB".parse()?;
        assert!("EN-gb" == tag && tag == "en-gb");
        assert!(tag.eq("eN-Gb") && "eN-Gb".eq(&tag));
        assert_eq!(AsRef::<str>::as_ref(&tag), "en-GB");
        assert_eq!(String::from(tag), "en-GB");
        Ok(())
    }

    #[test]
    fn debug_shows_the_views_as_the_text_they_cover() -> Result<(), ParseError> {
        let tag: LanguageTag = "EN-latn-x-Priv".parse()?;
        assert_eq!(format!("{:?}", tag.as_normal()), "Some(NormalTag(\"EN-latn-x-Priv\"))");
        assert_eq!(format!("{:?}", tag.canonical_case()), "CanonicalCase(\"en-Latn-x-priv\")");
        assert_eq!(format!("{:?}", tag.private_use()), "Some(PrivateUse(\"x-Priv\"))");
        Ok(())
    }
}
