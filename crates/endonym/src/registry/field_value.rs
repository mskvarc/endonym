//! The values of the registry's fields that hold one subtag or one tag.

use crate::tag::{LanguageTag, ParseError, StructureError};
use core::str::FromStr;

/// A value a registry field holds, read through the grammar and then held to the rules of RFC 5646 the grammar does not express.
pub(crate) trait FieldValue: FromStr<Err = ParseError> {
    /// Checks the rules beyond the grammar that a value of the type keeps.
    ///
    /// # Errors
    ///
    /// The [`StructureError`] of a tag that fails [`LanguageTag::check_structure`].
    fn check(&self) -> Result<(), StructureError>;
}

/// A `Tag`, `Preferred-Value` or `Prefix` tag passes the structure check. RFC 5646 section 3.1.8 makes a Prefix a valid tag, and a tag that repeats a variant or holds a reserved extended language subtag is no tag a registration may name.
impl FieldValue for LanguageTag {
    fn check(&self) -> Result<(), StructureError> {
        self.check_structure()
    }
}
