//! The extended language range, which holds its text as the grammar checked it.

use crate::{
    range::{BasicRange, ParseError, range_text::range_text},
    tag::{Rejected, TagText, comparison::compare_through_key},
};
use core::fmt;
use endonym_grammar::range::{is_wildcard, parse_extended_range};

/// An extended language range (RFC 4647 section 2.2), `(1*8ALPHA / "*") *("-" (1*8alphanum / "*"))`, held as its text in the storage `S`.
///
/// An extended range names subtags a tag must hold in order, with `*` for any subtag in its position; it is the range of extended filtering. Every basic range, and so every language tag, is spelled as an extended range too. The text keeps the case it was written in; equality, ordering and hashing ignore case, as RFC 4647 section 2 requires.
///
/// ```
/// use endonym::{range::ExtendedRange, tag::LanguageTag};
///
/// let range: ExtendedRange = "de-*-DE".parse()?;
/// assert!(range.matches(&LanguageTag::parse("de-Latn-DE")?));
/// assert!(!range.matches(&LanguageTag::parse("de-x-DE")?));
/// assert!("de-*x".parse::<ExtendedRange>().is_err());
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Copy)]
pub struct ExtendedRange<S = TagText> {
    /// The range as written.
    text: S,
}

// Shows the text as written, as `str` shows it, where a derive would show the storage.
impl<S: AsRef<str>> fmt::Debug for ExtendedRange<S> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_str(), formatter)
    }
}

impl<S: AsRef<str>> fmt::Display for ExtendedRange<S> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self.as_str(), formatter)
    }
}

impl<S: AsRef<str>> ExtendedRange<S> {
    /// Parses `text` as an extended language range, in any case.
    ///
    /// ```
    /// use endonym::range::{ExtendedRange, ParseErrorKind};
    ///
    /// let range = ExtendedRange::parse(String::from("*-CH"))?;
    /// assert!(range.has_wildcard());
    /// let text: String = range.into_inner();
    ///
    /// let rejected = ExtendedRange::parse("de1-*").err();
    /// assert_eq!(
    ///     rejected.map(|rejected| rejected.error().kind()),
    ///     Some(ParseErrorKind::DigitInFirstSubtag)
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// A [`Rejected`] that returns `text` with the [`ParseError`] naming its first defect when `text` is not an extended range.
    pub fn parse(text: S) -> Result<ExtendedRange<S>, Rejected<S, ParseError>> {
        match parse_extended_range(text.as_ref()) {
            Ok(()) => Ok(ExtendedRange { text }),
            Err(error) => Err(Rejected::new(text, error)),
        }
    }

    /// Whether a subtag of the range is `*`, which stands for any subtag in its position (RFC 4647 section 2.2).
    ///
    /// ```
    /// use endonym::range::ExtendedRange;
    ///
    /// assert!(ExtendedRange::parse("de-*-CH")?.has_wildcard());
    /// assert!(!ExtendedRange::parse("de-CH")?.has_wildcard());
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn has_wildcard(&self) -> bool {
        self.as_str().split('-').any(is_wildcard)
    }
}

compare_through_key!(ExtendedRange);

range_text!(ExtendedRange, parse_extended_range, "an extended language range");

// Converts between two range types, which no derive does. Every basic range is spelled as an extended range too.
impl<S> From<BasicRange<S>> for ExtendedRange<S> {
    /// The extended range spelled as `range`, keeping its storage. The basic ranges of RFC 4647 section 2.1 are extended ranges of section 2.2 without wildcards among other subtags.
    ///
    /// ```
    /// use endonym::range::{BasicRange, ExtendedRange};
    ///
    /// let range = ExtendedRange::from(BasicRange::parse("de-a")?);
    /// assert_eq!(range.as_str(), "de-a");
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    fn from(range: BasicRange<S>) -> ExtendedRange<S> {
        ExtendedRange::from_checked(range.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        range::{BasicRange, ExtendedRange, ParseError, ParseErrorKind},
        tag::{LanguageTag, Rejected},
    };
    use alloc::{borrow::Cow, format, string::String, sync::Arc};

    #[test]
    fn display_and_debug_show_the_range_as_written() -> Result<(), ParseError> {
        let range: ExtendedRange = "DE-*-ch".parse()?;
        assert_eq!(format!("{range} {range:?}"), "DE-*-ch \"DE-*-ch\"");
        Ok(())
    }

    #[test]
    fn a_range_converts_between_storages_keeping_its_text() -> Result<(), ParseError> {
        let owned = ExtendedRange::parse(String::from("*-Hant")).map_err(|rejected| rejected.error())?;
        assert_eq!(owned.as_borrowed().as_str(), "*-Hant");
        assert_eq!(owned.as_borrowed().to_owned_range().into_inner().as_str(), "*-Hant");
        assert_eq!(ExtendedRange::<&str>::try_from("*-Hant")?.into_inner(), "*-Hant");
        assert_eq!(
            ExtendedRange::try_from(String::from("*-Hant")).map_err(|rejected| rejected.error())?.as_str(),
            "*-Hant"
        );
        Ok(())
    }

    #[test]
    fn a_range_moved_into_another_storage_keeps_its_text() -> Result<(), ParseError> {
        for text in ["*", "*-Hant", "DE-*-ch"] {
            let string: ExtendedRange<String> = ExtendedRange::<&str>::try_from(text)?.into_storage();
            assert_eq!(string.as_str(), text);
            let shared: ExtendedRange<Arc<str>> = string.into_storage();
            assert_eq!(shared.as_str(), text);
        }
        Ok(())
    }

    #[test]
    fn a_range_in_a_borrowing_cow_outlives_its_text_once_moved_through_a_string() -> Result<(), ParseError> {
        let detached: ExtendedRange<Cow<'static, str>> = {
            let text = String::from("DE-*-ch");
            let range = ExtendedRange::parse(Cow::from(text.as_str())).map_err(|rejected| rejected.error())?;
            range.into_storage::<String>().into_storage()
        };
        assert_eq!(detached.as_str(), "DE-*-ch");
        Ok(())
    }

    #[test]
    fn each_conversion_from_text_refuses_a_malformed_range() {
        assert_eq!(
            "de-*x".parse::<ExtendedRange>().map_err(|error| (error.offset(), error.kind())).err(),
            Some((3, ParseErrorKind::InvalidCharacter('*')))
        );
        assert_eq!(
            ExtendedRange::<&str>::try_from("de--*").map_err(|error| (error.offset(), error.kind())),
            Err((3, ParseErrorKind::EmptySubtag))
        );
        assert_eq!("".parse::<ExtendedRange>().map_err(|error| error.kind()), Err(ParseErrorKind::Empty));
        assert_eq!(
            ExtendedRange::parse(String::from("e*")).err().map(Rejected::into_input),
            Some(String::from("e*"))
        );
    }

    #[test]
    fn a_tag_becomes_the_extended_range_spelled_like_it() -> anyhow::Result<()> {
        let tag = LanguageTag::<&str>::try_from("zh-min-nan")?;
        assert_eq!(ExtendedRange::from(tag).as_str(), "zh-min-nan");
        Ok(())
    }

    #[test]
    fn ranges_that_differ_only_in_case_are_equal_across_storages() -> Result<(), ParseError> {
        let borrowed = ExtendedRange::<&str>::try_from("de-*-CH")?;
        let owned: ExtendedRange = "DE-*-ch".parse()?;
        assert_eq!(borrowed, owned);
        assert_eq!(owned, "de-*-ch");
        Ok(())
    }

    #[test]
    fn a_wildcard_in_any_position_is_found() -> Result<(), ParseError> {
        for (text, wildcard) in [("*", true), ("*-CH", true), ("de-*", true), ("de-*-CH", true), ("de-CH", false), ("de", false)] {
            assert_eq!(ExtendedRange::<&str>::try_from(text)?.has_wildcard(), wildcard, "{text}");
        }
        Ok(())
    }

    #[test]
    fn a_basic_range_is_the_extended_range_spelled_like_it() -> Result<(), ParseError> {
        let basic = BasicRange::<&str>::try_from("de-a")?;
        assert_eq!(ExtendedRange::from(basic), "de-a");
        assert_eq!(String::from(ExtendedRange::<&str>::try_from("de-*-CH")?), "de-*-CH");
        Ok(())
    }
}
