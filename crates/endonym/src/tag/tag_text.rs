//! The text a tag or a language range holds in its default storage.

use alloc::string::String;
use core::fmt;
use smol_str::SmolStr;

/// The text of a tag or a language range in the default storage of [`LanguageTag`](crate::tag::LanguageTag), [`BasicRange`](crate::range::BasicRange) and [`ExtendedRange`](crate::range::ExtendedRange). It holds up to 23 bytes inline and shares longer text on the heap, so a clone never allocates.
///
/// The text is not checked. Equality, ordering and hashing compare it as written, case included, while the tag or range holding it compares regardless of case.
///
/// ```
/// use endonym::tag::{LanguageTag, TagText};
///
/// let tag: LanguageTag = "EN-gb".parse()?;
/// assert_eq!(tag, "en-GB");
/// let text: TagText = tag.into_inner();
/// assert_ne!(text, TagText::from("en-GB"));
/// assert_eq!(String::from(text), "EN-gb");
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TagText(pub(crate) SmolStr);

impl TagText {
    /// `text`, which lives for the whole program, held without a copy, as the bundled registry's tables hold their tags.
    #[cfg(feature = "bundled-registry")]
    pub(crate) const fn from_static(text: &'static str) -> TagText {
        TagText(SmolStr::new_static(text))
    }

    /// The text as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl fmt::Display for TagText {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self.as_str(), formatter)
    }
}

impl AsRef<str> for TagText {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl From<&str> for TagText {
    fn from(text: &str) -> TagText {
        TagText(SmolStr::from(text))
    }
}

impl From<String> for TagText {
    fn from(text: String) -> TagText {
        TagText(SmolStr::from(text))
    }
}

impl From<TagText> for String {
    fn from(text: TagText) -> String {
        String::from(text.0)
    }
}

#[cfg(test)]
mod tests {
    use crate::tag::TagText;
    use alloc::string::String;

    #[test]
    fn a_short_text_stays_inline_and_a_long_one_moves_to_the_heap() {
        assert!(!TagText::from("zh-Hant-TW").0.is_heap_allocated());
        assert!(TagText::from("sl-IT-rozaj-biske-1994-u-ca-gregory-x-private").0.is_heap_allocated());
    }

    #[test]
    fn the_text_converts_from_and_into_owned_strings_unchanged() {
        let text = TagText::from(String::from("EN-gb"));
        assert_eq!(text.as_str(), "EN-gb");
        assert_eq!(String::from(text), "EN-gb");
    }
}
