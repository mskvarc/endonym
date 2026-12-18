//! The error of parts that make no valid tag.

use crate::{
    subtag::Singleton,
    tag::{ParseError, StructureError},
};
use thiserror::Error;

/// Why [`TagParts::to_tag`](crate::build::TagParts::to_tag) refused its parts.
///
/// Not exhaustive, because a later release may refuse more.
///
/// ```
/// use endonym::{
///     build::{BuildError, ExtensionParts, TagParts},
///     tag::StructureError,
/// };
///
/// let repeated = TagParts::builder()
///     .language("de".parse()?)
///     .variants(["1996".parse()?, "1996".parse()?])
///     .build();
/// assert_eq!(
///     repeated.to_tag(),
///     Err(BuildError::Structure(StructureError::DuplicateVariant {
///         variant: "1996".parse()?,
///         offset: 8
///     }))
/// );
///
/// let empty = TagParts::builder()
///     .language("en".parse()?)
///     .extensions([ExtensionParts::new("a".parse()?, [])])
///     .build();
/// assert_eq!(
///     empty.to_tag(),
///     Err(BuildError::EmptyExtension("a".parse()?))
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Error)]
#[non_exhaustive]
pub enum BuildError {
    /// An extension without subtags, where RFC 5646 section 2.2.6 rule 6 requires at least one after the singleton.
    #[error("extension `{0}` has no subtags")]
    EmptyExtension(Singleton),
    /// A repeated variant or singleton, which RFC 5646 sections 2.2.5 and 2.2.6 forbid; the value is the first to repeat an earlier one.
    #[error(transparent)]
    Structure(#[from] StructureError),
    /// The parts written out make no well-formed tag (RFC 5646 section 2.1), because the text is longer than [`MAX_LENGTH`](crate::tag::MAX_LENGTH) bytes or an extended language subtag follows a primary language of four or more letters. The offset is counted in the text written.
    #[error(transparent)]
    Malformed(#[from] ParseError),
}

#[cfg(test)]
mod tests {
    use crate::{
        build::BuildError,
        tag::{ParseError, StructureError},
    };
    use alloc::string::ToString;

    #[test]
    fn a_message_names_the_offending_value() -> Result<(), ParseError> {
        assert_eq!(BuildError::EmptyExtension("a".parse()?).to_string(), "extension `a` has no subtags");
        assert_eq!(
            BuildError::Structure(StructureError::DuplicateVariant {
                variant: "1996".parse()?,
                offset: 8
            })
            .to_string(),
            "variant `1996` repeated at byte 8"
        );
        Ok(())
    }
}
