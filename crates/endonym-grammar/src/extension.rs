//! The `-u-` extension of a language tag, the Unicode locale extension of RFC 6067 with the grammar of Unicode Technical Standard #35 section 3.2, and the `-t-` extension, the transformed content extension of RFC 6497.
//!
//! A tag that is well-formed under RFC 5646 can still break these grammars, so each is read on demand from the extensions of a parsed tag, and its defects are reported at their byte offset in the tag.
//!
//! # Unicode locale extension
//!
//! - [`parse_unicode_extension`]: finds the `-u-` extension of a tag and reads it into a [`UnicodeExtensionSpan`].
//! - [`KeywordSplit`] and [`KeywordSpan`]: its keywords, each a key and its type subtags.
//! - [`key`]: checks that a text is one key.
//!
//! # Transformed content extension
//!
//! - [`parse_transformed_extension`]: finds the `-t-` extension of a tag and reads it into a [`TransformedExtensionSpan`].
//! - [`SourceSpan`]: its source language.
//! - [`FieldSplit`] and [`FieldSpan`]: its fields, each a separator and its subtags.
//! - [`field_separator`]: checks that a text is one field separator.
//!
//! # Errors
//!
//! - [`UnicodeParseError`]: the first defect of a `-u-` extension or a key and its byte offset, of a [`UnicodeParseErrorKind`].
//! - [`TransformedParseError`]: the first defect of a `-t-` extension or a field separator and its byte offset, of a [`TransformedParseErrorKind`].

mod extension_subtag_rule;
mod field_separator_set;
mod field_split;
mod keyword_split;
mod transformed_diagnosis;
mod transformed_extension_span;
mod transformed_failure;
mod transformed_parse_error;
mod transformed_rule;
mod unicode_diagnosis;
mod unicode_extension_span;
mod unicode_parse_error;
mod unicode_rule;

pub use field_split::{FieldSpan, FieldSplit};
pub use keyword_split::{KeywordSpan, KeywordSplit};
pub use transformed_extension_span::{SourceSpan, TransformedExtensionSpan};
pub use transformed_parse_error::{TransformedParseError, TransformedParseErrorKind};
pub use transformed_rule::{field_separator, parse_transformed_extension};
pub use unicode_extension_span::UnicodeExtensionSpan;
pub use unicode_parse_error::{UnicodeParseError, UnicodeParseErrorKind};
pub use unicode_rule::{key, parse_unicode_extension};
