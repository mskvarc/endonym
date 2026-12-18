//! The grammar of RFC 5646 language tags in section 2.1, and what a parse of it returns.
//!
//! # Parsing
//!
//! - [`parse_language_tag`]: parses a tag into its [`Layout`].
//! - [`MAX_LENGTH`]: the longest tag accepted, in bytes.
//!
//! # Structure
//!
//! - [`Layout`]: the kind of a tag, where each of its components ends, and its [`SubtagUniqueness`].
//! - [`TagKind`]: normal, private use or grandfathered.
//! - [`Grandfathered`]: the 26 grandfathered tags, each of a [`GrandfatheredClass`].
//! - [`SubtagUniqueness`]: whether a variant or a singleton repeats.
//! - [`ExtensionSplit`]: the extensions of a normal tag, each an [`ExtensionSpan`].
//!
//! # Errors
//!
//! - [`ParseError`]: the first defect of a text and its byte offset, of a [`ParseErrorKind`].
//! - [`Expected`] and [`ExpectedSet`]: what the grammar would have accepted where a subtag is misplaced.

pub(crate) mod diagnosis;
mod expected;
mod extension_split;
pub(crate) mod failure;
mod grandfathered;
pub(crate) mod language_tag_rule;
mod layout;
mod parse_error;
mod subtag_uniqueness;
mod tag_kind;
mod uniqueness;

pub use expected::{Expected, ExpectedSet};
pub use extension_split::{ExtensionSpan, ExtensionSplit};
pub use grandfathered::{Grandfathered, GrandfatheredClass};
pub use language_tag_rule::parse_language_tag;
pub use layout::{Layout, MAX_LENGTH};
pub use parse_error::{ParseError, ParseErrorKind};
pub use subtag_uniqueness::SubtagUniqueness;
pub use tag_kind::TagKind;
