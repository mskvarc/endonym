//! Basic filtering (RFC 4647 section 3.3.1), under which a basic range matches the tags it equals or is a prefix of, subtag for subtag.

use crate::{
    range::{BasicRange, filtered::Filtered},
    tag::{LanguageTag, TagKey},
};
use core::iter::FusedIterator;

impl<S: AsRef<str>> BasicRange<S> {
    /// Whether the range matches `tag` under basic filtering (RFC 4647 section 3.3.1), which it does when it is `*` or equals the tag or a prefix of it that a `-` follows, regardless of case.
    ///
    /// ```
    /// use endonym::{range::BasicRange, tag::LanguageTag};
    ///
    /// let range = BasicRange::parse("de")?;
    /// assert!(range.matches(&LanguageTag::parse("de-CH")?));
    /// assert!(!range.matches(&LanguageTag::parse("deu")?));
    /// assert!(BasicRange::parse("*")?.matches(&LanguageTag::parse("x-whatever")?));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn matches<T: AsRef<str>>(&self, tag: &LanguageTag<T>) -> bool {
        let range = self.as_str();
        self.is_wildcard()
            || tag
                .as_str()
                .split_at_checked(range.len())
                .is_some_and(|(prefix, rest)| TagKey::new(prefix) == TagKey::new(range) && (rest.is_empty() || rest.starts_with('-')))
    }
}

/// The tags of `tags` that a range of `priority_list` matches under basic filtering (RFC 4647 section 3.3.1). The tags the first range matches come first, in the order of `tags`, then those the next range matches, and so on, each tag once.
///
/// A priority list is the ranges in descending order of preference; quality weights, such as the `q` values of `Accept-Language`, are the caller's to sort by. The tags are read once per range, so their iterator is cloned.
///
/// ```
/// use endonym::{
///     range::{BasicRange, filter_basic},
///     tag::LanguageTag,
/// };
///
/// let priority_list: [BasicRange; 2] = ["fr".parse()?, "de".parse()?];
/// let tags: [LanguageTag; 3] = ["de-AT".parse()?, "fr-CA".parse()?, "en".parse()?];
/// let found: Vec<&str> = filter_basic(&priority_list, &tags)
///     .map(|tag| tag.as_str())
///     .collect();
/// assert_eq!(found, ["fr-CA", "de-AT"]);
/// # Ok::<(), anyhow::Error>(())
/// ```
pub fn filter_basic<'r, 't, R, T, P, A>(priority_list: P, tags: A) -> impl FusedIterator<Item = &'t LanguageTag<T>>
where
    R: AsRef<str> + 'r,
    T: AsRef<str> + 't,
    P: IntoIterator<Item = &'r BasicRange<R>>,
    A: IntoIterator<Item = &'t LanguageTag<T>>,
    A::IntoIter: Clone,
{
    Filtered::new(priority_list.into_iter(), tags.into_iter(), |range: &BasicRange<R>, tag: &LanguageTag<T>| {
        range.matches(tag)
    })
}

#[cfg(test)]
mod tests {
    use crate::{range::BasicRange, tag::LanguageTag};

    /// Whether the basic range `range` matches the tag `tag`; an error when either is refused.
    fn matches(range: &str, tag: &str) -> anyhow::Result<bool> {
        Ok(BasicRange::<&str>::try_from(range)?.matches(&LanguageTag::<&str>::try_from(tag)?))
    }

    #[test]
    fn a_range_matches_an_equal_tag_and_the_tags_it_prefixes_at_a_dash() -> anyhow::Result<()> {
        assert!(matches("de-de", "de-DE")?);
        assert!(matches("de-de", "de-DE-1996")?);
        assert!(!matches("de-de", "de-Deva")?);
        assert!(!matches("de", "deu")?);
        assert!(!matches("de-CH", "de")?);
        Ok(())
    }

    #[test]
    fn the_wildcard_matches_every_kind_of_tag() -> anyhow::Result<()> {
        let wildcard = BasicRange::<&str>::try_from("*")?;
        for tag in ["en", "x-whatever", "i-klingon", "zh-min-nan"] {
            assert!(wildcard.matches(&LanguageTag::<&str>::try_from(tag)?), "{tag}");
        }
        Ok(())
    }
}
