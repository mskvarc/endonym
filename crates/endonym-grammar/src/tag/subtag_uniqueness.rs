//! Whether a tag repeats a variant or a singleton.

/// Whether a tag repeats a variant (RFC 5646 section 2.2.5 rule 5) or an extension singleton (section 2.2.6 rule 3), compared case-insensitively.
///
/// Such a tag is well-formed under the grammar of section 2.1, so parsing accepts it, but it is never valid.
///
/// Exhaustive, because a tag either repeats one of them or does not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SubtagUniqueness {
    /// No variant and no singleton occurs twice.
    Unique,
    /// A variant or a singleton occurs twice.
    Duplicated,
}

impl SubtagUniqueness {
    /// Whether no variant and no singleton occurs twice.
    #[must_use]
    pub const fn is_unique(&self) -> bool {
        matches!(self, SubtagUniqueness::Unique)
    }

    /// Whether a variant or a singleton occurs twice.
    #[must_use]
    pub const fn is_duplicated(&self) -> bool {
        matches!(self, SubtagUniqueness::Duplicated)
    }

    /// `Duplicated` when either side is.
    pub(crate) const fn and(self, other: SubtagUniqueness) -> SubtagUniqueness {
        match (self, other) {
            (SubtagUniqueness::Unique, SubtagUniqueness::Unique) => SubtagUniqueness::Unique,
            (SubtagUniqueness::Duplicated, SubtagUniqueness::Unique | SubtagUniqueness::Duplicated)
            | (SubtagUniqueness::Unique, SubtagUniqueness::Duplicated) => SubtagUniqueness::Duplicated,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::tag::SubtagUniqueness;

    #[test]
    fn a_tag_is_duplicated_when_either_part_is() {
        let (unique, duplicated) = (SubtagUniqueness::Unique, SubtagUniqueness::Duplicated);
        assert!(unique.is_unique() && !unique.is_duplicated());
        assert!(duplicated.is_duplicated() && !duplicated.is_unique());
        assert!(unique.and(unique).is_unique());
        assert!(unique.and(duplicated).is_duplicated() && duplicated.and(unique).is_duplicated());
    }
}
