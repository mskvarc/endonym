//! The grammar of RFC 4647 language ranges in sections 2.1 and 2.2, and the subtags that matching tells apart.
//!
//! # Parsing
//!
//! - [`parse_basic_range`]: checks a basic language range, such as `de-CH` or `*`.
//! - [`parse_extended_range`]: checks an extended language range, such as `de-*-CH`.
//!
//! # Subtags in matching
//!
//! - [`is_wildcard`]: the wildcard `*`.
//! - [`is_singleton`]: a single letter or digit, where extended filtering stops and which lookup removes with the subtag after it.
//!
//! # Errors
//!
//! - [`ParseError`]: the first defect of a text and its byte offset, of a [`ParseErrorKind`].

mod diagnosis;
mod parse_error;
mod range_rule;

pub use parse_error::{ParseError, ParseErrorKind};
pub use range_rule::{is_singleton, is_wildcard, parse_basic_range, parse_extended_range};
