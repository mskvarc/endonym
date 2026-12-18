//! The kind of a language tag.

use crate::tag::Grandfathered;
use derive_more::IsVariant;

/// Which alternative of the `Language-Tag` production of RFC 5646 section 2.1 a tag matches.
///
/// Exhaustive, because the production has these three alternatives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, IsVariant)]
pub enum TagKind {
    /// A `langtag`, which is a primary language optionally followed by extended language subtags, a script, a region, variants, extensions and private use.
    Normal,
    /// A `privateuse` tag, which is `x` followed by private use subtags only.
    PrivateUse,
    /// One of the 26 grandfathered tags, including the regular ones that also match `langtag`.
    Grandfathered(Grandfathered),
}
