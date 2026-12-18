//! Extended filtering (RFC 4647 section 3.3.2), under which an extended range matches the tags that hold its subtags in order, wildcards and intervening subtags aside.

use crate::{
    range::{ExtendedRange, filtered::Filtered},
    tag::{LanguageTag, TagKey},
};
use core::{iter::FusedIterator, str::Split};
use endonym_grammar::range::{is_singleton, is_wildcard};

impl<S: AsRef<str>> ExtendedRange<S> {
    /// Whether the range matches `tag` under extended filtering (RFC 4647 section 3.3.2).
    ///
    /// The first subtags must match, or the range's must be `*`. Each later subtag of the range other than `*` must then occur further on in the tag, before any singleton the search would pass. The tag subtags between them are skipped. A singleton, which is any subtag of one letter or digit such as `x` or the one that starts an extension, ends the search. Subtags compare regardless of case.
    ///
    /// ```
    /// use endonym::{range::ExtendedRange, tag::LanguageTag};
    ///
    /// let range = ExtendedRange::parse("*-GB")?;
    /// assert!(range.matches(&LanguageTag::parse("en-GB")?));
    /// assert!(!range.matches(&LanguageTag::parse("en-US")?));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn matches<T: AsRef<str>>(&self, tag: &LanguageTag<T>) -> bool {
        self.matches_subtags(tag.as_str())
    }

    /// Whether the range matches the subtags of `tag` under extended filtering, where `tag` is the text of a tag, or of a tag cut where a subtag ends.
    pub(crate) fn matches_subtags(&self, tag: &str) -> bool {
        let mut range_subtags = self.as_str().split('-');
        let mut tag_subtags = tag.split('-');
        let first_matches = match (range_subtags.next(), tag_subtags.next()) {
            (Some(range_first), Some(tag_first)) => is_wildcard(range_first) || same_subtag(range_first, tag_first),
            (None, _) | (_, None) => false,
        };
        first_matches
            && range_subtags
                .filter(|subtag| !is_wildcard(subtag))
                .all(|wanted| found_before_singleton(wanted, &mut tag_subtags))
    }
}

/// Whether `wanted` is the next subtag of `tag_subtags` that is it or a singleton, reading `tag_subtags` through that subtag.
///
/// RFC 4647 section 3.3.2 checks a match before a singleton (steps 3.C and 3.D), so a range subtag finds a singleton equal to it; a tag that ends first fails (step 3.B).
fn found_before_singleton(wanted: &str, tag_subtags: &mut Split<'_, char>) -> bool {
    tag_subtags
        .find(|held| same_subtag(wanted, held) || is_singleton(held))
        .is_some_and(|held| same_subtag(wanted, held))
}

/// Whether two subtags are the same regardless of case (RFC 4647 section 2).
fn same_subtag(left: &str, right: &str) -> bool {
    TagKey::new(left) == TagKey::new(right)
}

/// The tags of `tags` that a range of `priority_list` matches under extended filtering (RFC 4647 section 3.3.2). The tags the first range matches come first, in the order of `tags`, then those the next range matches, and so on, each tag once.
///
/// A priority list is the ranges in descending order of preference; quality weights are the caller's to sort by. The tags are read once per range, so their iterator is cloned.
///
/// ```
/// use endonym::{
///     range::{ExtendedRange, filter_extended},
///     tag::LanguageTag,
/// };
///
/// let priority_list: [ExtendedRange; 2] = ["*-CH".parse()?, "de".parse()?];
/// let tags: [LanguageTag; 3] = ["de-DE".parse()?, "fr-CH".parse()?, "de-CH".parse()?];
/// let found: Vec<&str> = filter_extended(&priority_list, &tags)
///     .map(|tag| tag.as_str())
///     .collect();
/// assert_eq!(found, ["fr-CH", "de-CH", "de-DE"]);
/// # Ok::<(), anyhow::Error>(())
/// ```
pub fn filter_extended<'r, 't, R, T, P, A>(priority_list: P, tags: A) -> impl FusedIterator<Item = &'t LanguageTag<T>>
where
    R: AsRef<str> + 'r,
    T: AsRef<str> + 't,
    P: IntoIterator<Item = &'r ExtendedRange<R>>,
    A: IntoIterator<Item = &'t LanguageTag<T>>,
    A::IntoIter: Clone,
{
    Filtered::new(priority_list.into_iter(), tags.into_iter(), |range: &ExtendedRange<R>, tag: &LanguageTag<T>| {
        range.matches(tag)
    })
}

#[cfg(test)]
mod tests {
    use crate::{range::ExtendedRange, tag::LanguageTag};

    /// Whether the extended range `range` matches the tag `tag`; an error when either is refused.
    fn matches(range: &str, tag: &str) -> anyhow::Result<bool> {
        Ok(ExtendedRange::<&str>::try_from(range)?.matches(&LanguageTag::<&str>::try_from(tag)?))
    }

    #[test]
    fn a_wildcard_after_the_first_subtag_is_skipped() -> anyhow::Result<()> {
        assert!(matches("de-*", "de")?);
        assert!(matches("de-*-*", "de-CH")?);
        assert!(matches("de-*-CH", "de-CH")?);
        Ok(())
    }

    #[test]
    fn a_range_subtag_finds_a_singleton_equal_to_it() -> anyhow::Result<()> {
        assert!(matches("de-x-goethe", "de-DE-x-goethe")?);
        assert!(!matches("de-goethe", "de-DE-x-goethe")?);
        assert!(matches("en-u-ca", "en-u-ca-gregory")?);
        Ok(())
    }

    #[test]
    fn a_one_character_private_use_subtag_is_a_singleton_the_search_stops_at() -> anyhow::Result<()> {
        assert!(!matches("en-x-b", "en-x-a-b")?);
        assert!(matches("en-x-a-b", "en-x-a-b")?);
        Ok(())
    }

    #[test]
    fn grandfathered_and_private_use_tags_match_as_their_subtags() -> anyhow::Result<()> {
        assert!(matches("*-klingon", "i-klingon")?);
        assert!(matches("x-*", "x-whatever")?);
        assert!(matches("zh-nan", "zh-min-nan")?);
        Ok(())
    }
}
