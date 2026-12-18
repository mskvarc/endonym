//! The subtags of one component of a tag, as typed values.

use core::{
    fmt::{self, Debug, Formatter},
    iter::FusedIterator,
    ops::Range,
    str::Split,
};

/// The subtags of one component of a tag, such as its variants, as typed values in written order.
///
/// The iterator knows how many subtags remain and reads from both ends.
///
/// ```
/// use endonym::tag::LanguageTag;
///
/// let tag = LanguageTag::parse("sl-ROZAJ-biske-1994")?;
/// let mut variants = tag.variants();
/// assert_eq!(variants.len(), 3);
/// assert!(variants.next().is_some_and(|variant| variant == "rozaj"));
/// assert!(
///     variants
///         .next_back()
///         .is_some_and(|variant| variant == "1994")
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone)]
pub struct Subtags<'a, T> {
    /// The text of each subtag still to come; `None` when the component has no subtags.
    texts: Option<Split<'a, char>>,
    /// How many subtags are still to come.
    remaining: usize,
    /// Builds the value of a subtag the grammar has checked.
    value: fn(&'a str) -> T,
}

/// Each subtag of the component of `text` at `span`, whose subtags are each led by `-` as a component of a layout is, with the byte offset where it starts in `text`; none when `span` does not lie in `text`.
pub(crate) fn located(text: &str, span: Range<usize>) -> impl Iterator<Item = (usize, &str)> {
    let start = span.start;
    text.get(span).into_iter().flat_map(move |component| {
        component.match_indices('-').filter_map(move |(dash, _)| {
            let subtag = component.get(dash + 1..)?.split('-').next()?;
            Some((start + dash + 1, subtag))
        })
    })
}

impl<'a, T> Subtags<'a, T> {
    /// The subtags of `span`, each led by `-` as a component of a layout is; an empty span holds none.
    pub(crate) fn new(span: &'a str, value: fn(&'a str) -> T) -> Subtags<'a, T> {
        let texts = span.strip_prefix('-').map(|subtags| subtags.split('-'));
        let remaining = texts.clone().map_or(0, Iterator::count);
        Subtags { texts, remaining, value }
    }
}

impl<T> Iterator for Subtags<'_, T> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        let text = self.texts.as_mut()?.next()?;
        self.remaining = self.remaining.saturating_sub(1);
        Some((self.value)(text))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl<T> DoubleEndedIterator for Subtags<'_, T> {
    fn next_back(&mut self) -> Option<T> {
        let text = self.texts.as_mut()?.next_back()?;
        self.remaining = self.remaining.saturating_sub(1);
        Some((self.value)(text))
    }
}

impl<T> ExactSizeIterator for Subtags<'_, T> {}

// Lists the values still to come; a derive would show the split text and the address of the function that builds each value.
impl<T: Clone + Debug> Debug for Subtags<'_, T> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.debug_list().entries(self.clone()).finish()
    }
}

impl<T> FusedIterator for Subtags<'_, T> {}

#[cfg(test)]
mod tests {
    use crate::subtag::{Subtags, Variant};
    use alloc::{format, vec::Vec};

    /// `subtag` itself, so the iterator yields each subtag's text as written.
    fn text(subtag: &str) -> &str {
        subtag
    }

    #[test]
    fn each_subtag_of_a_span_is_read_in_written_order() {
        assert_eq!(Subtags::new("-rozaj-biske", text).collect::<Vec<_>>(), ["rozaj", "biske"]);
    }

    #[test]
    fn an_empty_span_holds_no_subtags() {
        let mut subtags = Subtags::new("", text);
        assert_eq!(subtags.len(), 0);
        assert_eq!(subtags.next(), None);
    }

    #[test]
    fn the_subtags_are_counted_and_read_from_both_ends() {
        let mut subtags = Subtags::new("-a-b-c", text);
        assert_eq!(subtags.len(), 3);
        assert_eq!(subtags.next_back(), Some("c"));
        assert_eq!(subtags.len(), 2);
        assert_eq!(subtags.next(), Some("a"));
        assert_eq!(subtags.next_back(), Some("b"));
        assert_eq!(subtags.len(), 0);
        assert_eq!(subtags.next(), None);
        assert_eq!(subtags.next_back(), None);
    }

    #[test]
    fn debug_lists_the_values_still_to_come() {
        let mut variants = Subtags::new("-rozaj-BISKE", Variant::from_checked);
        assert_eq!(format!("{variants:?}"), "[Variant(\"rozaj\"), Variant(\"biske\")]");
        variants.next();
        assert_eq!(format!("{variants:?}"), "[Variant(\"biske\")]");
    }
}
