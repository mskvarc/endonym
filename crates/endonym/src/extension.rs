//! The `-u-` and `-t-` extensions of a language tag, read through typed values. The `-u-` extension is the Unicode locale extension of RFC 6067, with the grammar of Unicode Technical Standard #35 section 3.2, and the `-t-` extension is the transformed content extension of RFC 6497.
//!
//! A tag that is well-formed under RFC 5646 can still break these grammars, so [`LanguageTag::unicode_extension`](crate::tag::LanguageTag::unicode_extension) and [`LanguageTag::transformed_extension`](crate::tag::LanguageTag::transformed_extension), and their counterparts on [`NormalTag`](crate::tag::NormalTag), read an extension when asked and return an error for one that breaks its grammar. Attributes, type subtags and field subtags are [`ExtensionSubtag`](crate::subtag::ExtensionSubtag) values.
//!
//! # Unicode locale extension
//!
//! - [`UnicodeExtension`]: the `-u-` extension, its attributes and keywords.
//! - [`Keywords`] and [`Keyword`]: its keywords, each a [`Key`] and its type subtags.
//! - [`Key`]: the key of a keyword, such as `ca`.
//!
//! # Transformed content extension
//!
//! - [`TransformedExtension`]: the `-t-` extension, its source language and fields.
//! - [`SourceTag`]: the language the content was transformed from.
//! - [`Fields`] and [`Field`]: its fields, each a [`FieldSeparator`] and its subtags.
//! - [`FieldSeparator`]: the separator that starts a field, such as `m0`.
//!
//! # Errors
//!
//! - [`UnicodeParseError`]: the first defect of a `-u-` extension or a key and its byte offset, of a [`UnicodeParseErrorKind`].
//! - [`TransformedParseError`]: the first defect of a `-t-` extension or a field separator and its byte offset, of a [`TransformedParseErrorKind`].

mod field;
mod field_separator;
mod key;
mod keyword;
mod source_tag;
mod tag_extensions;
mod transformed_extension;
mod unicode_extension;

pub use endonym_grammar::extension::{TransformedParseError, TransformedParseErrorKind, UnicodeParseError, UnicodeParseErrorKind};
pub use field::{Field, Fields};
pub use field_separator::FieldSeparator;
pub use key::Key;
pub use keyword::{Keyword, Keywords};
pub use source_tag::SourceTag;
pub use transformed_extension::TransformedExtension;
pub use unicode_extension::UnicodeExtension;
