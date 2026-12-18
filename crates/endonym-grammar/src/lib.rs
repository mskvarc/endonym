//! The BCP 47 grammar behind `endonym`.
//!
//! Depend on `endonym` rather than on this crate.
//!
//! # Namespaces
//!
//! - [`tag`]: RFC 5646 language tags, parsed by [`tag::parse_language_tag`] into a [`tag::Layout`].
//! - [`subtag`]: checks that a text is exactly one subtag of a given kind.
//! - [`range`]: RFC 4647 basic and extended language ranges, and the subtags matching tells apart.
//! - [`extension`]: the `-u-` extension of RFC 6067 and the `-t-` extension of RFC 6497, read from a tag's extensions.
//! - [`record_jar`]: the record-jar format of the IANA Language Subtag Registry and the dates it holds.
#![no_std]

use winnow::stream::LocatingSlice;

mod core_rules;
pub mod extension;
mod located_error;
pub mod range;
pub mod record_jar;
pub mod subtag;
pub mod tag;

/// The input every rule of every grammar reads, a text that reports the byte offset of each token it hands out.
pub(crate) type Input<'i> = LocatingSlice<&'i str>;
