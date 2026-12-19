//! The error of parts that make no valid tag.

use crate::{
    subtag::Singleton,
    tag::{ParseError, StructureError},
};
use core::{error::Error, fmt};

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
/// let repeated = TagParts::new("de".parse()?).variants(["1996".parse()?, "1996".parse()?]);
/// assert_eq!(
///     repeated.to_tag(),
///     Err(BuildError::Structure(StructureError::DuplicateVariant {
///         variant: "1996".parse()?,
///         offset: 8
///     }))
/// );
///
/// let empty = TagParts::new("en".parse()?).extensions([ExtensionParts::new("a".parse()?, [])]);
/// assert_eq!(
///     empty.to_tag(),
///     Err(BuildError::EmptyExtension("a".parse()?))
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum BuildError {
    /// An extension without subtags, where RFC 5646 section 2.2.6 rule 6 requires at least one after the singleton.
    EmptyExtension(Singleton),
    /// A repeated variant or singleton, which RFC 5646 sections 2.2.5 and 2.2.6 forbid; the value is the first to repeat an earlier one.
    Structure(StructureError),
    /// The parts written out make no well-formed tag (RFC 5646 section 2.1), because the text is longer than [`MAX_LENGTH`](crate::tag::MAX_LENGTH) bytes or an extended language subtag follows a primary language of four or more letters. The offset is counted in the text written.
    Malformed(ParseError),
}

impl fmt::Display for BuildError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BuildError::EmptyExtension(singleton) => write!(formatter, "extension `{singleton}` has no subtags"),
            BuildError::Structure(error) => fmt::Display::fmt(error, formatter),
            BuildError::Malformed(error) => fmt::Display::fmt(error, formatter),
        }
    }
}

// The wrapped errors stand for the build error, so their source is its source.
impl Error for BuildError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            BuildError::EmptyExtension(_) => None,
            BuildError::Structure(error) => error.source(),
            BuildError::Malformed(error) => error.source(),
        }
    }
}

impl From<StructureError> for BuildError {
    fn from(error: StructureError) -> BuildError {
        BuildError::Structure(error)
    }
}

impl From<ParseError> for BuildError {
    fn from(error: ParseError) -> BuildError {
        BuildError::Malformed(error)
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        build::BuildError,
        tag::{LanguageTag, ParseError, StructureError},
    };
    use alloc::string::ToString;
    use core::error::Error;

    #[test]
    fn a_wrapped_error_converts_into_a_build_error_and_shows_through_it() -> anyhow::Result<()> {
        let malformed = LanguageTag::<&str>::try_from("en_US")
            .err()
            .ok_or_else(|| anyhow::anyhow!("en_US is malformed"))?;
        let error = BuildError::from(malformed);
        assert_eq!(error, BuildError::Malformed(malformed));
        assert_eq!(error.to_string(), malformed.to_string());
        assert!(error.source().is_none());
        Ok(())
    }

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
