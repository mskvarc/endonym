//! The constructors the expansions of `basic_range!` and `extended_range!` call, which build a range in a `const` item from a text the grammar checked at compile time.

use crate::range::{BasicRange, ExtendedRange};

impl<'a> BasicRange<&'a str> {
    /// The basic range `text`, which the grammar has checked.
    ///
    /// Not part of the API. The expansion of [`basic_range!`](crate::basic_range!) calls it once the macro has checked `text` at compile time, which is what lets a range initialise a `const` item. A text that is not a basic range makes a range that matches and looks up wrongly, though never with a panic.
    #[doc(hidden)]
    #[must_use]
    pub const fn from_macro(text: &'a str) -> BasicRange<&'a str> {
        BasicRange::from_checked(text)
    }
}

impl<'a> ExtendedRange<&'a str> {
    /// The extended range `text`, which the grammar has checked.
    ///
    /// Not part of the API. The expansion of [`extended_range!`](crate::extended_range!) calls it once the macro has checked `text` at compile time, which is what lets a range initialise a `const` item. A text that is not an extended range makes a range that matches wrongly, though never with a panic.
    #[doc(hidden)]
    #[must_use]
    pub const fn from_macro(text: &'a str) -> ExtendedRange<&'a str> {
        ExtendedRange::from_checked(text)
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        range::{BasicRange, ExtendedRange, LookupTrim, ParseError, filter_basic, filter_extended, lookup},
        tag::LanguageTag,
    };
    use alloc::vec::Vec;

    #[test]
    fn a_checked_text_builds_the_range_its_parse_gives() -> Result<(), ParseError> {
        for text in ["*", "de", "de-a", "DE-ch-1996"] {
            let built = BasicRange::from_macro(text);
            assert_eq!(built.as_str(), text);
            assert_eq!(built, BasicRange::<&str>::try_from(text)?);
        }
        for text in ["*-*", "de-*-DE", "*-GB", "en-*"] {
            let built = ExtendedRange::from_macro(text);
            assert_eq!(built.as_str(), text);
            assert_eq!(built, ExtendedRange::<&str>::try_from(text)?);
        }
        Ok(())
    }

    #[test]
    fn a_forged_text_matches_and_looks_up_without_a_panic() -> anyhow::Result<()> {
        let tags: Vec<LanguageTag<&str>> = ["de", "de-CH-1996", "x-a", "i-klingon", "en-a-bbb-x-c"]
            .into_iter()
            .map(LanguageTag::try_from)
            .collect::<Result<_, _>>()?;
        for text in ["", "-", "--", "*-", "-*", "a-", "x-", "**", "de--CH", "\u{e9}-*", "1-2-3", "*-x-*"] {
            let basic = BasicRange::from_macro(text);
            let extended = ExtendedRange::from_macro(text);
            for tag in &tags {
                let _: (bool, bool) = (basic.matches(tag), extended.matches(tag));
            }
            for trim in [LookupTrim::KeepAll, LookupTrim::DropExtensionsAndPrivateUse] {
                assert!(basic.lookup_candidates(trim).count() <= text.len() + 1, "{text:?}");
                let _: Option<&LanguageTag<&str>> = lookup([&basic], &tags, trim);
            }
            assert!(filter_basic([&basic], &tags).count() <= tags.len(), "{text:?}");
            assert!(filter_extended([&extended], &tags).count() <= tags.len(), "{text:?}");
        }
        Ok(())
    }
}
