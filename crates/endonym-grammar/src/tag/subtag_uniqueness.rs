//! Whether a tag repeats a variant or a singleton.

use derive_more::IsVariant;

/// Whether a tag repeats a variant (RFC 5646 section 2.2.5 rule 5) or an extension singleton (section 2.2.6 rule 3), compared case-insensitively.
///
/// Such a tag is well-formed under the grammar of section 2.1, so parsing accepts it, but it is never valid.
///
/// Exhaustive, because a tag either repeats one of them or does not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, IsVariant)]
pub enum SubtagUniqueness {
    /// No variant and no singleton occurs twice.
    Unique,
    /// A variant or a singleton occurs twice.
    Duplicated,
}

impl SubtagUniqueness {
    /// `Duplicated` when either side is.
    pub(crate) const fn and(self, other: SubtagUniqueness) -> SubtagUniqueness {
        match (self, other) {
            (SubtagUniqueness::Unique, SubtagUniqueness::Unique) => SubtagUniqueness::Unique,
            (SubtagUniqueness::Duplicated, SubtagUniqueness::Unique | SubtagUniqueness::Duplicated)
            | (SubtagUniqueness::Unique, SubtagUniqueness::Duplicated) => SubtagUniqueness::Duplicated,
        }
    }
}
