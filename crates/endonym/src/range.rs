//! Language ranges of RFC 4647 and the matching of tags against them by basic and extended filtering and by lookup.
//!
//! # Ranges
//!
//! - [`BasicRange`]: a basic range such as `de-CH` or `*`, the range of basic filtering and lookup.
//! - [`ExtendedRange`]: an extended range such as `de-*-CH`, the range of extended filtering.
//!
//! # Filtering
//!
//! - [`filter_basic`]: the tags a priority list of basic ranges matches, one range at a time through [`BasicRange::matches`].
//! - [`filter_extended`]: the same for extended ranges, through [`ExtendedRange::matches`].
//!
//! # Lookup
//!
//! - [`lookup`]: the one available tag that best matches a priority list of basic ranges.
//! - [`LookupCandidates`]: the ranges lookup tries for one range, from [`BasicRange::lookup_candidates`].
//! - [`LookupTrim`]: whether lookup removes extensions and private use before comparing.
//!
//! # Errors
//!
//! - [`ParseError`]: the first defect of a text and its byte offset, of a [`ParseErrorKind`]; [`Rejected`](crate::tag::Rejected) returns a refused owned text with it.

mod basic_filtering;
mod basic_range;
mod extended_filtering;
mod extended_range;
mod filtered;
mod lookup;
#[cfg(feature = "macros")]
mod macro_support;
mod range_text;

pub use basic_filtering::filter_basic;
pub use basic_range::BasicRange;
pub use endonym_grammar::range::{ParseError, ParseErrorKind};
pub use extended_filtering::filter_extended;
pub use extended_range::ExtendedRange;
pub use lookup::{LookupCandidates, LookupTrim, lookup};
