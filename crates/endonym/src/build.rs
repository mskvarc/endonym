//! Language tags built from typed parts. A built tag is written in the case RFC 5646 section 2.1.1 recommends, with its extensions in order, and refused when RFC 5646 makes it invalid whatever the registry holds.
//!
//! # Building
//!
//! - [`TagParts`]: the parts of a normal tag, given to [`TagParts::new`] and its setters and written as a tag by [`TagParts::to_tag`].
//! - [`ExtensionParts`]: one extension of the tag to build, its singleton and its subtags.
//!
//! # Errors
//!
//! - [`BuildError`]: why parts make no valid tag.

mod build_error;
mod extension_parts;
mod tag_parts;

pub use build_error::BuildError;
pub use extension_parts::ExtensionParts;
pub use tag_parts::TagParts;
