//! What the grammar would have accepted at the offset where a tag broke off.

use core::fmt;

/// One thing the grammar of RFC 5646 section 2.1 accepts at some position of a tag.
///
/// Exhaustive, because the grammar of RFC 5646 is fixed and a tag can expect nothing else.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Expected {
    /// A primary language subtag, `2*3ALPHA / 4ALPHA / 5*8ALPHA`.
    Language,
    /// An extended language subtag, `3ALPHA`, which only a primary language of two or three letters takes.
    Extlang,
    /// A script subtag, `4ALPHA`.
    Script,
    /// A region subtag, `2ALPHA / 3DIGIT`.
    Region,
    /// A variant subtag, `5*8alphanum / (DIGIT 3alphanum)`.
    Variant,
    /// The singleton that starts an extension, an `alphanum` other than `x`.
    Singleton,
    /// A subtag of an extension, `2*8alphanum`.
    ExtensionSubtag,
    /// The singleton `x` that starts private use.
    PrivateUse,
    /// A subtag of private use, `1*8alphanum`.
    PrivateUseSubtag,
    /// The end of the input.
    End,
}

impl fmt::Display for Expected {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expected::Language => formatter.write_str("a language subtag"),
            Expected::Extlang => formatter.write_str("an extended language subtag"),
            Expected::Script => formatter.write_str("a script subtag"),
            Expected::Region => formatter.write_str("a region subtag"),
            Expected::Variant => formatter.write_str("a variant subtag"),
            Expected::Singleton => formatter.write_str("an extension singleton"),
            Expected::ExtensionSubtag => formatter.write_str("an extension subtag"),
            Expected::PrivateUse => formatter.write_str("the private use singleton `x`"),
            Expected::PrivateUseSubtag => formatter.write_str("a private use subtag"),
            Expected::End => formatter.write_str("the end of the input"),
        }
    }
}

impl Expected {
    /// Every item, in the order of the grammar.
    const ALL: [Expected; 10] = [
        Expected::Language,
        Expected::Extlang,
        Expected::Script,
        Expected::Region,
        Expected::Variant,
        Expected::Singleton,
        Expected::ExtensionSubtag,
        Expected::PrivateUse,
        Expected::PrivateUseSubtag,
        Expected::End,
    ];

    /// The bit that stands for this item in an [`ExpectedSet`].
    const fn bit(self) -> u16 {
        1 << self as u16
    }
}

/// A set of [`Expected`] items, which holds everything the grammar would have accepted at one offset.
///
/// Its `Display` lists the items in the order of the grammar, as in "a variant subtag, an extension singleton, the private use singleton `x` or the end of the input".
///
/// ```
/// # use endonym_grammar::tag::{Expected, ExpectedSet};
/// let expected: ExpectedSet = [Expected::Language, Expected::PrivateUse]
///     .into_iter()
///     .collect();
/// assert!(!expected.contains(Expected::Script));
/// assert_eq!(expected.len(), 2);
/// assert_eq!(format!("{expected:?}"), "{Language, PrivateUse}");
/// assert_eq!(
///     expected.to_string(),
///     "a language subtag or the private use singleton `x`"
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ExpectedSet {
    /// One bit per item, at the position [`Expected::bit`] gives it.
    bits: u16,
}

impl ExpectedSet {
    /// The set holding `expected` alone.
    pub(crate) const fn only(expected: Expected) -> ExpectedSet {
        ExpectedSet { bits: expected.bit() }
    }

    /// This set with `expected` added.
    pub(crate) const fn with(self, expected: Expected) -> ExpectedSet {
        ExpectedSet {
            bits: self.bits | expected.bit(),
        }
    }

    /// The items of both sets.
    pub(crate) const fn union(self, other: ExpectedSet) -> ExpectedSet {
        ExpectedSet { bits: self.bits | other.bits }
    }

    /// Whether `expected` is in the set.
    #[must_use]
    pub const fn contains(self, expected: Expected) -> bool {
        self.bits & expected.bit() != 0
    }

    /// How many items the set holds.
    #[must_use]
    pub fn len(self) -> usize {
        self.iter().count()
    }

    /// Whether the set holds nothing.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.bits == 0
    }

    /// The items in the order of the grammar, as [`Expected`] declares them.
    pub fn iter(self) -> impl Iterator<Item = Expected> {
        Expected::ALL.into_iter().filter(move |&expected| self.contains(expected))
    }
}

impl FromIterator<Expected> for ExpectedSet {
    fn from_iter<I: IntoIterator<Item = Expected>>(items: I) -> ExpectedSet {
        items.into_iter().fold(ExpectedSet::default(), ExpectedSet::with)
    }
}

// Lists the items; a derive would show the bits that hold them.
impl fmt::Debug for ExpectedSet {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_set().entries(self.iter()).finish()
    }
}

// Written by hand, because the set reads as an English list joined by commas and a final "or", which no derive produces.
impl fmt::Display for ExpectedSet {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let last = self.len().saturating_sub(1);
        self.iter().enumerate().try_for_each(|(index, expected)| {
            let separator = if index == 0 {
                ""
            } else if index == last {
                " or "
            } else {
                ", "
            };
            write!(formatter, "{separator}{expected}")
        })
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use crate::tag::{Expected, ExpectedSet};
    use std::{string::ToString, vec::Vec};

    #[test]
    fn one_item_reads_alone() {
        assert_eq!(ExpectedSet::only(Expected::End).to_string(), "the end of the input");
    }

    #[test]
    fn an_item_added_again_stays_in_the_set() {
        let expected = ExpectedSet::only(Expected::Region).with(Expected::Region);
        assert!(expected.contains(Expected::Region));
        assert_eq!(expected.len(), 1);
    }

    #[test]
    fn several_items_read_as_a_list_in_grammar_order() {
        let expected: ExpectedSet = [Expected::End, Expected::Variant, Expected::PrivateUse, Expected::Singleton]
            .into_iter()
            .collect();
        assert_eq!(
            expected.to_string(),
            "a variant subtag, an extension singleton, the private use singleton `x` or the end of the input"
        );
    }

    #[test]
    fn every_item_has_a_bit_of_its_own_in_grammar_order() {
        assert!(Expected::ALL.is_sorted());
        for (index, expected) in Expected::ALL.into_iter().enumerate() {
            assert_eq!(expected.bit(), 1 << index, "{expected:?}");
        }
    }

    #[test]
    fn the_empty_set_holds_nothing() {
        let empty = ExpectedSet::default();
        assert!(empty.is_empty());
        assert_eq!(empty.len(), 0);
        assert_eq!(empty.iter().next(), None);
        assert_eq!(empty.to_string(), "");
    }

    #[test]
    fn union_and_with_collect_every_item() {
        let expected = ExpectedSet::only(Expected::Script)
            .with(Expected::Region)
            .union(ExpectedSet::only(Expected::End));
        assert_eq!(expected.iter().collect::<Vec<_>>(), [Expected::Script, Expected::Region, Expected::End]);
        assert_eq!(expected.len(), 3);
        assert!(!expected.is_empty());
    }
}
