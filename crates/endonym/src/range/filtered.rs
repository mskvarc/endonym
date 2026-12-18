//! The iteration both filterings share, which yields the tags each range of a priority list matches, in priority order, each tag once.

use alloc::vec::Vec;
use core::iter::{Enumerate, FusedIterator};

/// The tags of `tags` that some range of `ranges` matches. The tags the first range matches come first, in the order of `tags`, then those the second matches that the first did not, and so on (RFC 4647 section 3.3, results in descending level of preference).
///
/// Each tag is yielded once, for the first range that matches it, so the result is a set. The tags are read once per range from a fresh clone of their iterator, and a tag is told apart from an equal one by its position.
pub(crate) struct Filtered<P: Iterator, A, M> {
    /// The ranges after the current one, in priority order.
    ranges: P,
    /// The range whose matches are being read; `None` once every range is read.
    range: Option<P::Item>,
    /// The tags from the first, cloned for each range.
    tags: A,
    /// The tags of the current range's pass not read yet, with their positions.
    pass: Enumerate<A>,
    /// Whether the tag at each position has been yielded; positions past the end have not.
    taken: Vec<bool>,
    /// Whether a range matches a tag.
    matches: M,
}

impl<P, A, M> Filtered<P, A, M>
where
    P: Iterator,
    A: Iterator + Clone,
{
    /// The tags of `tags` that a range of `ranges` matches, as `matches` decides.
    pub(crate) fn new(mut ranges: P, tags: A, matches: M) -> Filtered<P, A, M> {
        let range = ranges.next();
        Filtered {
            ranges,
            range,
            pass: tags.clone().enumerate(),
            tags,
            taken: Vec::new(),
            matches,
        }
    }
}

impl<P, A, M> Iterator for Filtered<P, A, M>
where
    P: Iterator<Item: Copy>,
    A: Iterator<Item: Copy> + Clone,
    M: FnMut(P::Item, A::Item) -> bool,
{
    type Item = A::Item;

    fn next(&mut self) -> Option<A::Item> {
        loop {
            let range = self.range?;
            let taken = &mut self.taken;
            let matches = &mut self.matches;
            let found = self
                .pass
                .find(|&(position, tag)| taken.get(position).is_none_or(|&yielded| !yielded) && matches(range, tag));
            if let Some((position, tag)) = found {
                if taken.len() <= position {
                    taken.resize(position + 1, false);
                }
                if let Some(yielded) = taken.get_mut(position) {
                    *yielded = true;
                }
                return Some(tag);
            }
            self.range = self.ranges.next();
            self.pass = self.tags.clone().enumerate();
        }
    }
}

impl<P, A, M> FusedIterator for Filtered<P, A, M>
where
    P: Iterator<Item: Copy>,
    A: Iterator<Item: Copy> + Clone,
    M: FnMut(P::Item, A::Item) -> bool,
{
}

#[cfg(test)]
mod tests {
    use crate::range::filtered::Filtered;
    use alloc::vec::Vec;

    /// Whether `text` starts with `prefix`, standing in for a range matching a tag.
    fn starts_with(prefix: &&str, text: &&str) -> bool {
        text.starts_with(*prefix)
    }

    #[test]
    fn matches_come_in_priority_order_then_input_order() {
        let ranges = ["f", "d"];
        let texts = ["da", "fc", "d"];
        let found: Vec<&&str> = Filtered::new(ranges.iter(), texts.iter(), starts_with).collect();
        assert_eq!(found, [&"fc", &"da", &"d"]);
    }

    #[test]
    fn a_text_two_ranges_match_comes_once_for_the_first() {
        let ranges = ["d", "da", "f"];
        let texts = ["da", "fa", "d"];
        let found: Vec<&&str> = Filtered::new(ranges.iter(), texts.iter(), starts_with).collect();
        assert_eq!(found, [&"da", &"d", &"fa"]);
    }

    #[test]
    fn equal_texts_at_two_positions_are_two_matches() {
        let ranges = ["d"];
        let texts = ["d", "d"];
        assert_eq!(Filtered::new(ranges.iter(), texts.iter(), starts_with).count(), 2);
    }

    #[test]
    fn no_ranges_or_no_texts_match_nothing_and_stay_done() {
        let none: [&str; 0] = [];
        let mut found = Filtered::new(none.iter(), ["d"].iter(), starts_with);
        assert_eq!(found.next(), None);
        assert_eq!(found.next(), None);
        assert_eq!(Filtered::new(["d"].iter(), none.iter(), starts_with).next(), None);
    }
}
