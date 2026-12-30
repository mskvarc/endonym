//! Language tags of RFC 5646, parsed once and then read through typed components that the parse located.
//!
//! # Tags
//!
//! - [`LanguageTag`]: a well-formed tag in a storage of the caller's choice, of a [`TagKind`].
//! - [`TagText`]: the default storage of tags and ranges.
//! - [`Rejected`]: a text refused as a tag or a range, returned with the [`ParseError`] that says why, or for a range the [`range::ParseError`](crate::range::ParseError).
//! - [`Grandfathered`]: the 26 grandfathered tags, each of a [`GrandfatheredClass`].
//!
//! # Components
//!
//! - [`NormalTag`]: a normal tag read through its components.
//! - [`Extensions`] and [`Extension`]: the extensions of a normal tag.
//! - [`PrivateUse`]: the private use section of a tag.
//!
//! # Comparison and case
//!
//! - [`TagKey`]: the case-insensitive key that tags compare, order and hash by, and that maps keyed by tags are searched with.
//! - [`CanonicalCase`]: a tag written in the case RFC 5646 section 2.1.1 recommends.
//!
//! # Validity without the registry
//!
//! - [`StructureError`]: a repeated variant or singleton, or an extended language subtag in a reserved position.
//!
//! # Errors
//!
//! - [`ParseError`]: the first defect of a text and its byte offset, of a [`ParseErrorKind`].
//! - [`Expected`] and [`ExpectedSet`]: what the grammar would have accepted where a subtag is misplaced.
//!
//! # Limits
//!
//! - [`MAX_LENGTH`]: the longest tag, in bytes; RFC 5646 section 4.4.1 asks for the limit to be documented.

mod canonical_case;
pub(crate) mod comparison;
mod extensions;
mod language_tag;
#[cfg(feature = "macros")]
mod macro_support;
mod normal_tag;
mod private_use;
mod rejected;
mod structure_check;
mod tag_key;
mod tag_text;

pub use canonical_case::CanonicalCase;
// Not part of the API. The expansion of `tag!` names it, to pass on whether the parse at compile time found a repeat.
#[doc(hidden)]
pub use endonym_grammar::tag::SubtagUniqueness;
pub use endonym_grammar::tag::{Expected, ExpectedSet, Grandfathered, GrandfatheredClass, MAX_LENGTH, ParseError, ParseErrorKind, TagKind};
pub use extensions::{Extension, Extensions};
pub use language_tag::LanguageTag;
pub use normal_tag::NormalTag;
pub use private_use::PrivateUse;
pub use rejected::Rejected;
pub use structure_check::StructureError;
pub use tag_key::TagKey;
pub use tag_text::TagText;
