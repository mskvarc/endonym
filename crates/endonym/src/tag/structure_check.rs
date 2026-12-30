//! The defects of a well-formed tag that make it invalid whatever the registry holds.

use crate::{
    subtag::{Extlang, Singleton, Variant, subtags::located},
    tag::{LanguageTag, TagKind},
};
use alloc::collections::BTreeSet;
use core::{error::Error, fmt};

/// A defect that makes a well-formed tag invalid whatever the IANA Language Subtag Registry holds.
///
/// Not exhaustive, because a later release may report more such defects.
///
/// ```
/// use endonym::tag::{LanguageTag, StructureError};
///
/// let tag = LanguageTag::parse("de-1996-1996")?;
/// assert_eq!(
///     tag.check_structure(),
///     Err(StructureError::DuplicateVariant {
///         variant: "1996".parse()?,
///         offset: 8
///     })
/// );
/// assert_eq!(LanguageTag::parse("de-1996")?.check_structure(), Ok(()));
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum StructureError {
    /// A variant occurs twice, which RFC 5646 section 2.2.5 rule 5 forbids; the variant is the first to repeat an earlier one.
    DuplicateVariant {
        /// The repeated variant in lowercase, such as `1996` for `de-1996-1996`.
        variant: Variant,
        /// Byte offset of its repeat in the tag.
        offset: usize,
    },
    /// Two extensions start with the same singleton, which RFC 5646 section 2.2.6 rule 3 forbids; the singleton is the first to repeat an earlier one.
    DuplicateSingleton {
        /// The repeated singleton in lowercase, such as `a` for `ar-a-aaa-A-bbb`.
        singleton: Singleton,
        /// Byte offset of its repeat in the tag.
        offset: usize,
    },
    /// An extended language subtag in the second or third position, which RFC 5646 section 2.2.2 rule 4 reserves permanently; the subtag is the first in such a position.
    ReservedExtlang {
        /// The extended language subtag in lowercase, such as `yue` for `zh-cmn-yue`.
        extlang: Extlang,
        /// Byte offset of the subtag in the tag.
        offset: usize,
    },
}

impl fmt::Display for StructureError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StructureError::DuplicateVariant { variant, offset } => write!(formatter, "variant `{variant}` repeated at byte {offset}"),
            StructureError::DuplicateSingleton { singleton, offset } => {
                write!(formatter, "extension singleton `{singleton}` repeated at byte {offset}")
            }
            StructureError::ReservedExtlang { extlang, offset } => {
                write!(formatter, "extended language subtag `{extlang}` in a reserved position at byte {offset}")
            }
        }
    }
}

impl Error for StructureError {}

impl StructureError {
    /// Byte offset of the defect in the tag.
    ///
    /// ```
    /// use endonym::tag::LanguageTag;
    ///
    /// let error = LanguageTag::parse("ar-a-aaa-b-bbb-a-ccc")?
    ///     .check_structure()
    ///     .err();
    /// assert_eq!(error.map(|error| error.offset()), Some(15));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn offset(&self) -> usize {
        match *self {
            StructureError::DuplicateVariant { offset, .. }
            | StructureError::DuplicateSingleton { offset, .. }
            | StructureError::ReservedExtlang { offset, .. } => offset,
        }
    }
}

impl<S: AsRef<str>> LanguageTag<S> {
    /// Checks the rules of RFC 5646 that need no registry and that the grammar does not express. A tag passes with no extended language subtag in a reserved position, no repeated variant and no repeated singleton. A private use or grandfathered tag passes.
    ///
    /// Defects are reported in the order of the tag, so extended language subtags come first, then variants, then extensions.
    ///
    /// ```
    /// use endonym::tag::{LanguageTag, StructureError};
    ///
    /// let tag = LanguageTag::parse("zh-cmn-yue")?;
    /// assert_eq!(
    ///     tag.check_structure(),
    ///     Err(StructureError::ReservedExtlang {
    ///         extlang: "yue".parse()?,
    ///         offset: 7
    ///     })
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The first [`StructureError`] in the tag, when there is one.
    pub fn check_structure(&self) -> Result<(), StructureError> {
        if self.kind() != TagKind::Normal {
            return Ok(());
        }
        let (text, layout) = (self.as_str(), self.layout());
        if let Some((offset, extlang)) = located(text, layout.extlangs()).nth(1) {
            return Err(StructureError::ReservedExtlang {
                extlang: Extlang::from_checked(extlang),
                offset,
            });
        }
        if layout.uniqueness().is_duplicated() {
            let variants = located(text, layout.variants()).map(|(offset, variant)| (Variant::from_checked(variant), offset));
            if let Some((variant, offset)) = first_repeat(variants) {
                return Err(StructureError::DuplicateVariant { variant, offset });
            }
            let singletons = self.extensions().map(|extension| (extension.singleton(), extension.offset()));
            if let Some((singleton, offset)) = first_repeat(singletons) {
                return Err(StructureError::DuplicateSingleton { singleton, offset });
            }
        }
        Ok(())
    }
}

/// The first of `values` whose value equals one before it, with its offset.
fn first_repeat<T: Ord + Copy>(values: impl IntoIterator<Item = (T, usize)>) -> Option<(T, usize)> {
    let mut seen = BTreeSet::new();
    values.into_iter().find(|&(value, _)| !seen.insert(value))
}

#[cfg(test)]
mod tests {
    use crate::tag::{LanguageTag, ParseError, StructureError, structure_check::first_repeat};

    /// The structural check of `text`, or the error that refuses `text` as a tag.
    fn check(text: &str) -> Result<Result<(), StructureError>, ParseError> {
        Ok(LanguageTag::<&str>::try_from(text)?.check_structure())
    }

    #[test]
    fn a_tag_without_defects_passes() -> Result<(), ParseError> {
        for text in [
            "en-US",
            "zh-yue-HK",
            "sl-rozaj-biske-1994",
            "en-a-bbb-b-ccc-x-a",
            "x-a-a",
            "i-default",
            "zh-min-nan",
        ] {
            assert_eq!(check(text)?, Ok(()), "{text}");
        }
        Ok(())
    }

    #[test]
    fn the_first_variant_to_repeat_is_reported_regardless_of_case() -> Result<(), ParseError> {
        assert_eq!(
            check("sl-rozaj-biske-ROZAJ-biske")?,
            Err(StructureError::DuplicateVariant {
                variant: "rozaj".parse()?,
                offset: 15
            })
        );
        Ok(())
    }

    #[test]
    fn the_first_singleton_to_repeat_is_reported_regardless_of_case() -> Result<(), ParseError> {
        assert_eq!(
            check("ar-a-aaa-b-bbb-A-ccc")?,
            Err(StructureError::DuplicateSingleton {
                singleton: "a".parse()?,
                offset: 15
            })
        );
        Ok(())
    }

    #[test]
    fn defects_are_reported_in_the_order_of_the_tag() -> Result<(), ParseError> {
        assert_eq!(
            check("zh-abc-def-1996-1996-a-bb-a-cc")?,
            Err(StructureError::ReservedExtlang {
                extlang: "def".parse()?,
                offset: 7
            })
        );
        assert_eq!(
            check("de-1996-1996-a-bb-a-cc")?,
            Err(StructureError::DuplicateVariant {
                variant: "1996".parse()?,
                offset: 8
            })
        );
        Ok(())
    }

    #[test]
    fn first_repeat_finds_the_earliest_value_seen_before() {
        assert_eq!(first_repeat([(1, 0), (2, 1), (3, 2), (2, 3), (1, 4)]), Some((2, 3)));
        assert_eq!(first_repeat([(1, 0), (2, 1), (3, 2)]), None);
    }
}
