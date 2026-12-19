//! The kind of a language tag.

use crate::tag::Grandfathered;

/// Which alternative of the `Language-Tag` production of RFC 5646 section 2.1 a tag matches.
///
/// Exhaustive, because the production has these three alternatives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TagKind {
    /// A `langtag`, which is a primary language optionally followed by extended language subtags, a script, a region, variants, extensions and private use.
    Normal,
    /// A `privateuse` tag, which is `x` followed by private use subtags only.
    PrivateUse,
    /// One of the 26 grandfathered tags, including the regular ones that also match `langtag`.
    Grandfathered(Grandfathered),
}

impl TagKind {
    /// Whether the tag is a normal tag, a `langtag`.
    #[must_use]
    pub const fn is_normal(&self) -> bool {
        matches!(self, TagKind::Normal)
    }

    /// Whether the tag is a private use tag.
    #[must_use]
    pub const fn is_private_use(&self) -> bool {
        matches!(self, TagKind::PrivateUse)
    }

    /// Whether the tag is one of the grandfathered tags.
    #[must_use]
    pub const fn is_grandfathered(&self) -> bool {
        matches!(self, TagKind::Grandfathered(_))
    }
}

#[cfg(test)]
mod tests {
    use crate::tag::{Grandfathered, TagKind};

    #[test]
    fn each_kind_answers_only_its_own_question() {
        for (kind, answers) in [
            (TagKind::Normal, [true, false, false]),
            (TagKind::PrivateUse, [false, true, false]),
            (TagKind::Grandfathered(Grandfathered::IKlingon), [false, false, true]),
        ] {
            assert_eq!([kind.is_normal(), kind.is_private_use(), kind.is_grandfathered()], answers);
        }
    }
}
