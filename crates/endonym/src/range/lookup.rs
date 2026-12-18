//! Lookup (RFC 4647 section 3.4), which finds the one available tag that best matches a priority list by truncating each range until a tag equals it.

use crate::{range::BasicRange, tag::LanguageTag};
use core::iter::FusedIterator;
use endonym_grammar::range::is_singleton;

/// Whether lookup compares ranges and tags with their extensions and private use subtags, or without them (RFC 4647 section 3.4).
///
/// The fallback of lookup removes extensions and private use subtags first, since they come last. Section 3.4 also allows an implementation to remove them from the range before the lookup, provided it removes them from the tags it compares too, so that a range such as `de-CH-u-co-phonebk` finds the tag `de-CH-x-region`.
///
/// Exhaustive, because section 3.4 allows these two choices.
///
/// ```
/// use endonym::{
///     range::{BasicRange, LookupTrim, lookup},
///     tag::LanguageTag,
/// };
///
/// let priority_list: [BasicRange; 1] = ["de-CH-u-co-phonebk".parse()?];
/// let available: [LanguageTag; 1] = ["de-CH-x-region".parse()?];
/// assert_eq!(
///     lookup(&priority_list, &available, LookupTrim::KeepAll),
///     None
/// );
/// assert_eq!(
///     lookup(
///         &priority_list,
///         &available,
///         LookupTrim::DropExtensionsAndPrivateUse
///     ),
///     available.first()
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LookupTrim {
    /// Compare every subtag, as the fallback sequence of section 3.4 does.
    #[default]
    KeepAll,
    /// Remove the extensions and private use of each range and of each available tag before comparing them, by cutting every subtag from the first singleton after the first subtag. A range or tag that starts with a singleton, such as the private use tag `x-whatever` or the grandfathered tag `i-klingon`, is private use or grandfathered as a whole and keeps all of its subtags.
    DropExtensionsAndPrivateUse,
}

impl LookupTrim {
    /// `text`, a range or a tag, without the subtags this choice removes; `None` only for a text whose subtags do not end on character boundaries, which no range or tag has.
    fn apply(self, text: &str) -> Option<&str> {
        match self {
            LookupTrim::KeepAll => Some(text),
            LookupTrim::DropExtensionsAndPrivateUse => without_extensions_and_private_use(text),
        }
    }
}

/// `text` up to its first singleton after the first subtag; all of `text` when its first subtag is a singleton or it holds no other.
fn without_extensions_and_private_use(text: &str) -> Option<&str> {
    let mut subtags = text.split('-');
    let first = subtags.next()?;
    if is_singleton(first) {
        return Some(text);
    }
    let kept: usize = subtags.take_while(|subtag| !is_singleton(subtag)).map(|subtag| subtag.len() + 1).sum();
    text.get(..first.len() + kept)
}

/// The ranges lookup tries for one basic range, most specific first (RFC 4647 section 3.4), from [`BasicRange::lookup_candidates`].
///
/// Each next range drops the last subtag, together with the singletons that would end the range then, so an extension or private use singleton goes with the subtag after it. The sequence ends where nothing is left; the wildcard `*` has none.
///
/// ```
/// use endonym::range::{BasicRange, LookupTrim};
///
/// let range = BasicRange::parse("zh-Hant-CN-x-private1-private2")?;
/// let candidates: Vec<&str> = range
///     .lookup_candidates(LookupTrim::KeepAll)
///     .map(|candidate| candidate.into_inner())
///     .collect();
/// assert_eq!(
///     candidates,
///     [
///         "zh-Hant-CN-x-private1-private2",
///         "zh-Hant-CN-x-private1",
///         "zh-Hant-CN",
///         "zh-Hant",
///         "zh"
///     ]
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone)]
pub struct LookupCandidates<'a> {
    /// The next range of the sequence; `None` once the sequence is done.
    next: Option<&'a str>,
}

impl<'a> Iterator for LookupCandidates<'a> {
    type Item = BasicRange<&'a str>;

    fn next(&mut self) -> Option<BasicRange<&'a str>> {
        let candidate = self.next?;
        self.next = shorter(candidate);
        Some(BasicRange::from_checked(candidate))
    }
}

impl FusedIterator for LookupCandidates<'_> {}

/// The range after `candidate` in the fallback, which is `candidate` without its last subtag and without the singletons that would then end it; `None` when nothing is left.
fn shorter(candidate: &str) -> Option<&str> {
    let mut rest = candidate.rsplit_once('-')?.0;
    loop {
        match rest.rsplit_once('-') {
            Some((before, last)) if is_singleton(last) => rest = before,
            Some(_) => return Some(rest),
            None => return (!is_singleton(rest)).then_some(rest),
        }
    }
}

impl<S: AsRef<str>> BasicRange<S> {
    /// The ranges lookup tries for this one, most specific first (RFC 4647 section 3.4), after removing what `trim` removes.
    ///
    /// ```
    /// use endonym::range::{BasicRange, LookupTrim};
    ///
    /// let range = BasicRange::parse("de-CH-1996-u-co-phonebk")?;
    /// let candidates: Vec<&str> = range
    ///     .lookup_candidates(LookupTrim::DropExtensionsAndPrivateUse)
    ///     .map(|candidate| candidate.into_inner())
    ///     .collect();
    /// assert_eq!(candidates, ["de-CH-1996", "de-CH", "de"]);
    /// assert_eq!(
    ///     BasicRange::parse("*")?
    ///         .lookup_candidates(LookupTrim::KeepAll)
    ///         .count(),
    ///     0
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn lookup_candidates(&self, trim: LookupTrim) -> LookupCandidates<'_> {
        let next = if self.is_wildcard() { None } else { trim.apply(self.as_str()) };
        LookupCandidates { next }
    }
}

/// The tag of `available` that lookup (RFC 4647 section 3.4) finds for `priority_list`; `None` when no range finds one.
///
/// Each range of the priority list, in order, tries its [lookup candidates](BasicRange::lookup_candidates) against `available`; the first available tag equal to a candidate, regardless of case, is the result. The wildcard `*` finds nothing and is skipped. `None` is where the caller's default applies, which section 3.4.1 leaves to the application. The default can be a default tag, `i-default`, an error, or another lookup with a default range, which section 3.4.1 asks to be appended to the end of the priority list.
///
/// A priority list is the ranges in descending order of preference; quality weights are the caller's to sort by. The available tags are read once per candidate, so their iterator is cloned.
///
/// ```
/// use endonym::{
///     range::{BasicRange, LookupTrim, lookup},
///     tag::LanguageTag,
/// };
///
/// let priority_list: [BasicRange; 1] = ["de-ch".parse()?];
/// let available: [LanguageTag; 2] = ["de-CH-1996".parse()?, "de".parse()?];
/// let found = lookup(&priority_list, &available, LookupTrim::KeepAll);
/// assert_eq!(found.map(|tag| tag.as_str()), Some("de"));
/// # Ok::<(), anyhow::Error>(())
/// ```
pub fn lookup<'r, 't, R, T, P, A>(priority_list: P, available: A, trim: LookupTrim) -> Option<&'t LanguageTag<T>>
where
    R: AsRef<str> + 'r,
    T: AsRef<str> + 't,
    P: IntoIterator<Item = &'r BasicRange<R>>,
    A: IntoIterator<Item = &'t LanguageTag<T>>,
    A::IntoIter: Clone,
{
    let available = available.into_iter();
    priority_list
        .into_iter()
        .flat_map(|range| range.lookup_candidates(trim))
        .find_map(|candidate| available.clone().find(|tag| trim.apply(tag.as_str()).is_some_and(|text| candidate == text)))
}

#[cfg(test)]
mod tests {
    use crate::range::{
        BasicRange,
        LookupTrim,
        lookup::{shorter, without_extensions_and_private_use},
    };
    use alloc::{
        string::{String, ToString},
        vec::Vec,
    };

    /// The candidates lookup tries for `range` under `trim`, longest first.
    fn candidates(range: &str, trim: LookupTrim) -> anyhow::Result<Vec<String>> {
        Ok(BasicRange::<&str>::try_from(range)?
            .lookup_candidates(trim)
            .map(|candidate| candidate.to_string())
            .collect())
    }

    #[test]
    fn a_singleton_goes_with_the_subtag_after_it() {
        assert_eq!(shorter("de-a-bbb"), Some("de"));
        assert_eq!(shorter("de-a-b-ccc"), Some("de"));
        assert_eq!(shorter("de-a"), Some("de"));
        assert_eq!(shorter("x-whatever"), None);
        assert_eq!(shorter("de"), None);
    }

    #[test]
    fn a_text_loses_everything_from_its_first_singleton_after_the_first_subtag() {
        assert_eq!(without_extensions_and_private_use("de-CH-u-co-phonebk"), Some("de-CH"));
        assert_eq!(without_extensions_and_private_use("en-x-a-b"), Some("en"));
        assert_eq!(without_extensions_and_private_use("de-CH-1996"), Some("de-CH-1996"));
        assert_eq!(without_extensions_and_private_use("x-a-b"), Some("x-a-b"));
        assert_eq!(without_extensions_and_private_use("i-klingon"), Some("i-klingon"));
    }

    #[test]
    fn a_range_that_starts_with_a_singleton_is_tried_whole_only() -> anyhow::Result<()> {
        assert_eq!(candidates("x-whatever", LookupTrim::KeepAll)?, ["x-whatever"]);
        assert_eq!(candidates("i-klingon", LookupTrim::DropExtensionsAndPrivateUse)?, ["i-klingon"]);
        Ok(())
    }

    #[test]
    fn a_range_ending_in_a_singleton_is_tried_as_written_first() -> anyhow::Result<()> {
        assert_eq!(candidates("de-a", LookupTrim::KeepAll)?, ["de-a", "de"]);
        Ok(())
    }
}
