//! The basic language range, which holds its text as the grammar checked it.

use crate::{
    range::{ParseError, range_text::range_text},
    tag::{Rejected, TagText, comparison::compare_through_key},
};
use core::fmt;
use endonym_grammar::range::{is_wildcard, parse_basic_range};

/// A basic language range (RFC 4647 section 2.1), `(1*8ALPHA *("-" 1*8alphanum)) / "*"`, held as its text in the storage `S`.
///
/// A basic range has the syntax of a language tag without its well-formedness rules, so `de-a` is a basic range though not a tag, and every [`LanguageTag`](crate::tag::LanguageTag) converts into one. It is the range of basic filtering and of lookup. The text keeps the case it was written in; equality, ordering and hashing ignore case, as RFC 4647 section 2 requires.
///
/// ```
/// use endonym::{range::BasicRange, tag::LanguageTag};
///
/// let range: BasicRange = "de-de".parse()?;
/// assert!(range.matches(&LanguageTag::parse("de-DE-1996")?));
/// assert!(!range.matches(&LanguageTag::parse("de-Latn-DE")?));
/// assert_eq!(range, "DE-DE");
/// assert!("de_DE".parse::<BasicRange>().is_err());
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Copy)]
pub struct BasicRange<S = TagText> {
    /// The range as written.
    text: S,
}

// Shows the text as written, as `str` shows it, where a derive would show the storage.
impl<S: AsRef<str>> fmt::Debug for BasicRange<S> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_str(), formatter)
    }
}

impl<S: AsRef<str>> fmt::Display for BasicRange<S> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self.as_str(), formatter)
    }
}

impl<S: AsRef<str>> BasicRange<S> {
    /// Parses `text` as a basic language range, in any case.
    ///
    /// ```
    /// use endonym::range::{BasicRange, ParseErrorKind};
    ///
    /// let range = BasicRange::parse(String::from("de-CH"))?;
    /// assert!(!range.is_wildcard());
    /// let text: String = range.into_inner();
    ///
    /// let rejected = BasicRange::parse("de-*").err();
    /// assert_eq!(
    ///     rejected.map(|rejected| rejected.error().kind()),
    ///     Some(ParseErrorKind::MisplacedWildcard)
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// A [`Rejected`] that returns `text` with the [`ParseError`] naming its first defect when `text` is not a basic range.
    pub fn parse(text: S) -> Result<BasicRange<S>, Rejected<S, ParseError>> {
        match parse_basic_range(text.as_ref()) {
            Ok(()) => Ok(BasicRange { text }),
            Err(error) => Err(Rejected::new(text, error)),
        }
    }

    /// Whether the range is `*`, which basic filtering matches with every tag (RFC 4647 section 3.3.1) and lookup skips (section 3.4).
    ///
    /// ```
    /// use endonym::range::BasicRange;
    ///
    /// assert!(BasicRange::parse("*")?.is_wildcard());
    /// assert!(!BasicRange::parse("de")?.is_wildcard());
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn is_wildcard(&self) -> bool {
        is_wildcard(self.as_str())
    }
}

compare_through_key!(BasicRange);

range_text!(BasicRange, parse_basic_range, "a basic language range");

#[cfg(test)]
mod tests {
    use crate::{
        range::{BasicRange, ParseError, ParseErrorKind},
        tag::{LanguageTag, Rejected},
    };
    use alloc::{borrow::Cow, format, string::String, sync::Arc};

    #[test]
    fn display_and_debug_show_the_range_as_written() -> Result<(), ParseError> {
        let range: BasicRange = "DE-ch".parse()?;
        assert_eq!(format!("{range} {range:?}"), "DE-ch \"DE-ch\"");
        Ok(())
    }

    #[test]
    fn a_range_converts_between_storages_keeping_its_text() -> Result<(), ParseError> {
        let owned = BasicRange::parse(String::from("zh-Hant")).map_err(|rejected| rejected.error())?;
        assert_eq!(owned.as_borrowed().as_str(), "zh-Hant");
        assert_eq!(owned.as_borrowed().to_owned_range().into_inner().as_str(), "zh-Hant");
        assert_eq!(BasicRange::<&str>::try_from("zh-Hant")?.into_inner(), "zh-Hant");
        assert_eq!(
            BasicRange::try_from(String::from("zh-Hant")).map_err(|rejected| rejected.error())?.as_str(),
            "zh-Hant"
        );
        Ok(())
    }

    #[test]
    fn a_range_moved_into_another_storage_keeps_its_text() -> Result<(), ParseError> {
        for text in ["*", "de-a", "ZH-hant"] {
            let string: BasicRange<String> = BasicRange::<&str>::try_from(text)?.into_storage();
            assert_eq!(string.as_str(), text);
            let shared: BasicRange<Arc<str>> = string.into_storage();
            assert_eq!(shared.as_str(), text);
        }
        Ok(())
    }

    #[test]
    fn a_range_in_a_borrowing_cow_outlives_its_text_once_moved_through_a_string() -> Result<(), ParseError> {
        let detached: BasicRange<Cow<'static, str>> = {
            let text = String::from("ZH-hant");
            let range = BasicRange::parse(Cow::from(text.as_str())).map_err(|rejected| rejected.error())?;
            range.into_storage::<String>().into_storage()
        };
        assert_eq!(detached.as_str(), "ZH-hant");
        Ok(())
    }

    #[test]
    fn each_conversion_from_text_refuses_a_malformed_range() {
        assert_eq!(
            "1de".parse::<BasicRange>().map_err(|error| error.kind()).err(),
            Some(ParseErrorKind::DigitInFirstSubtag)
        );
        assert_eq!(
            BasicRange::<&str>::try_from("de-").map_err(|error| (error.offset(), error.kind())),
            Err((3, ParseErrorKind::EmptySubtag))
        );
        assert_eq!("".parse::<BasicRange>().map_err(|error| error.kind()), Err(ParseErrorKind::Empty));
        assert_eq!(
            BasicRange::parse(String::from("de_DE")).err().map(Rejected::into_input),
            Some(String::from("de_DE"))
        );
    }

    #[test]
    fn ranges_that_differ_only_in_case_are_equal_across_storages() -> Result<(), ParseError> {
        let borrowed = BasicRange::<&str>::try_from("de-CH")?;
        let owned: BasicRange = "DE-ch".parse()?;
        assert_eq!(borrowed, owned);
        assert_eq!(owned, "de-ch");
        assert!(borrowed < "de-DE".parse::<BasicRange>()?);
        Ok(())
    }

    #[test]
    fn a_tag_becomes_the_range_spelled_like_it() -> anyhow::Result<()> {
        let tag = LanguageTag::<&str>::try_from("i-klingon")?;
        assert_eq!(BasicRange::from(tag).as_str(), "i-klingon");
        Ok(())
    }
}
