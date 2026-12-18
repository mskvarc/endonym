//! BCP 47 language tags, as RFC 5646 defines them, and the language ranges and matching of RFC 4647.
//!
//! A tag is parsed once into a [`tag::LanguageTag`], which keeps the text as written and where each of its components lies, and is then read through typed subtag values without parsing again; the `-u-` and `-t-` extensions are read with their own grammars when asked. Nothing panics on any input, and the crate is `no_std` with `alloc`.
//!
//! ```
//! use endonym::{subtag::Language, tag::LanguageTag};
//!
//! let tag: LanguageTag = "SL-it-Nedis".parse()?;
//! assert!(tag.region().is_some_and(|region| region == "IT"));
//! assert_eq!(tag.canonical_case().to_string(), "sl-IT-nedis");
//! assert_eq!(tag, "sl-IT-nedis");
//!
//! // Text that only lives for a while, such as a header value, is borrowed.
//! fn primary_language(header: &str) -> anyhow::Result<Option<Language>> {
//!     let tag = LanguageTag::try_from(header)?;
//!     Ok(tag.language())
//! }
//! assert_eq!(primary_language("de-CH")?, Some("de".parse()?));
//! # Ok::<(), anyhow::Error>(())
//! ```
//!
//! A tag is matched against RFC 4647 language ranges by filtering and lookup.
//!
//! ```
//! use endonym::{
//!     range::{BasicRange, LookupTrim, lookup},
//!     tag::LanguageTag,
//! };
//!
//! let priority_list: [BasicRange; 2] = ["fr-CH".parse()?, "de".parse()?];
//! let available: [LanguageTag; 2] = ["de-AT".parse()?, "fr".parse()?];
//! let found = lookup(&priority_list, &available, LookupTrim::KeepAll);
//! assert_eq!(found.map(|tag| tag.as_str()), Some("fr"));
//! # Ok::<(), anyhow::Error>(())
//! ```
//!
//! The `-u-` and `-t-` extensions of a tag are read through typed values when asked, since a well-formed tag can still break their grammars.
//!
//! ```
//! use endonym::tag::LanguageTag;
//!
//! let tag: LanguageTag = "ja-Latn-t-ja-u-ca-japanese".parse()?;
//! let key = "ca".parse()?;
//! let calendar = tag
//!     .unicode_extension()?
//!     .and_then(|unicode| unicode.keyword(key));
//! assert_eq!(
//!     calendar.and_then(|keyword| keyword.types().next()),
//!     Some("japanese".parse()?)
//! );
//! let source = tag
//!     .transformed_extension()?
//!     .and_then(|transformed| transformed.source());
//! assert_eq!(source.map(|source| source.language()), Some("ja".parse()?));
//! # Ok::<(), anyhow::Error>(())
//! ```
//!
//! A tag is built from typed parts and written in the case RFC 5646 recommends.
//!
//! ```
//! use endonym::build::TagParts;
//!
//! let tag = TagParts::builder()
//!     .language("sr".parse()?)
//!     .script("latn".parse()?)
//!     .region("rs".parse()?)
//!     .build()
//!     .to_tag()?;
//! assert_eq!(tag.as_str(), "sr-Latn-RS");
//! # Ok::<(), anyhow::Error>(())
//! ```
//!
//! With the `macros` feature, a tag or a range written in the source is checked when the program compiles and can initialise a `const` or `static` item; see [Macros](#macros).
//!
//! # Namespaces
//!
//! - [`tag`](mod@tag): language tags, their components, comparison, canonical case and the checks that need no registry.
//! - [`subtag`]: single subtags as typed values.
//! - [`range`]: basic and extended language ranges, filtering and lookup.
//! - [`extension`]: the `-u-` and `-t-` extensions of a tag, read through typed values.
//! - [`build`]: tags built from typed parts.
#![cfg_attr(
    feature = "registry",
    doc = "- [`registry`](mod@registry): the IANA Language Subtag Registry, validity of tags against it, the advice it gives on them, and the canonical and extlang forms of tags, with the `registry` feature; the registry compiled into the crate with `bundled-registry`."
)]
#![cfg_attr(
    not(feature = "registry"),
    doc = "- `registry`: the IANA Language Subtag Registry, validity of tags against it, the advice it gives on them, and the canonical and extlang forms of tags, with the `registry` feature; the registry compiled into the crate with `bundled-registry`."
)]
//!
//! # Macros
//!
//! With the `macros` feature:
#![doc = ""]
#![cfg_attr(
    feature = "macros",
    doc = "- [`tag!`](macro@tag): a language tag checked at compile time.\n- [`basic_range!`](macro@basic_range) and [`extended_range!`](macro@extended_range): language ranges checked at compile time."
)]
#![cfg_attr(
    not(feature = "macros"),
    doc = "- `tag!`: a language tag checked at compile time.\n- `basic_range!` and `extended_range!`: language ranges checked at compile time."
)]
//!
//! The expansions name the crate `endonym`. A crate that renames the dependency, as `lang = { package = "endonym" }`, makes the name available with `extern crate lang as endonym;`.
//!
//! # Features
//!
//! - `registry`: the `registry` namespace, with a reader for a registry text, the records it loads, and validity, advice and the canonical and extlang forms against any registry. Its records carry dates but no free text.
//! - `bundled-registry`: the registry of File-Date 2026-11-30 compiled into the crate as static tables, `BundledRegistry`; implies `registry`.
//! - `registry-descriptions`: the descriptions and comments of the registry's records too, which make up most of its tables; implies `registry`.
//! - `macros`: the macros above.
//! - `serde`: a tag or a range serialises as its text and deserialises through the parser, and a subtag value likewise, in the case RFC 5646 section 2.1.1 recommends. A field of type `LanguageTag<&'a str>` borrows from the input with `#[serde(borrow)]`, which a deserializer allows only for text without escapes; the default storage takes any text.
#![no_std]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate alloc;

/// A basic language range (RFC 4647 section 2.1), checked at compile time.
///
/// `basic_range!("de-CH")` is the [`BasicRange<&'static str>`](range::BasicRange) that [`BasicRange::parse`](range::BasicRange::parse) returns for the text, checked when the program compiles, so it costs nothing at runtime and initialises `const` and `static` items.
///
/// ```
/// use endonym::{range::BasicRange, tag::LanguageTag};
///
/// const SWISS_GERMAN: BasicRange<&str> = endonym::basic_range!("de-CH");
/// assert!(SWISS_GERMAN.matches(&LanguageTag::parse("de-CH-1996")?));
/// assert!(!SWISS_GERMAN.matches(&LanguageTag::parse("de-Latn-CH")?));
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// The argument is one string literal, raw or with escapes, and without a suffix. A text that is not a basic range does not compile. The error is spanned on the literal and names the first defect and its byte offset, as the [`range::ParseError`] of a parse does, here "not a well-formed basic language range: wildcard in a basic range of more than one subtag at byte 3".
///
/// ```compile_fail
/// let range = endonym::basic_range!("de-*");
/// ```
#[cfg(feature = "macros")]
pub use endonym_macros::basic_range;
/// An extended language range (RFC 4647 section 2.2), checked at compile time.
///
/// `extended_range!("de-*-CH")` is the [`ExtendedRange<&'static str>`](range::ExtendedRange) that [`ExtendedRange::parse`](range::ExtendedRange::parse) returns for the text, checked when the program compiles, so it costs nothing at runtime and initialises `const` and `static` items.
///
/// ```
/// use endonym::{range::ExtendedRange, tag::LanguageTag};
///
/// const GERMAN_IN_GERMANY: ExtendedRange<&str> = endonym::extended_range!("de-*-DE");
/// assert!(GERMAN_IN_GERMANY.matches(&LanguageTag::parse("de-Latn-DE")?));
/// assert!(!GERMAN_IN_GERMANY.matches(&LanguageTag::parse("de-x-DE")?));
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// The argument is one string literal, raw or with escapes, and without a suffix. A text that is not an extended range does not compile. The error is spanned on the literal and names the first defect and its byte offset, as the [`range::ParseError`] of a parse does, here "not a well-formed extended language range: invalid character '*' at byte 3".
///
/// ```compile_fail
/// let range = endonym::extended_range!("de-*x");
/// ```
#[cfg(feature = "macros")]
pub use endonym_macros::extended_range;
/// A well-formed language tag (RFC 5646 section 2.2.9), checked at compile time.
///
/// `tag!("en-GB")` is the [`LanguageTag<&'static str>`](tag::LanguageTag) that [`LanguageTag::parse`](tag::LanguageTag::parse) returns for the text. The parse runs when the program compiles, so the tag costs nothing at runtime and initialises `const` and `static` items. As with `parse`, a tag that repeats a variant or a singleton, or has a second or third extended language subtag, is well-formed and accepted; [`LanguageTag::check_structure`](tag::LanguageTag::check_structure) reports it.
///
/// ```
/// use endonym::tag::LanguageTag;
///
/// const BRITISH_ENGLISH: LanguageTag<&str> = endonym::tag!("en-GB");
/// assert_eq!(BRITISH_ENGLISH.region(), Some("GB".parse()?));
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// The argument is one string literal, raw or with escapes, and without a suffix. A text that is not a well-formed tag does not compile. The error is spanned on the literal and names the first defect and its byte offset in the text, as the [`tag::ParseError`] of a parse does, here "not a well-formed language tag: invalid character '_' at byte 2".
///
/// ```compile_fail
/// let tag = endonym::tag!("en_GB");
/// ```
#[cfg(feature = "macros")]
pub use endonym_macros::tag;

pub mod build;
pub mod extension;
pub mod range;
#[cfg(feature = "registry")]
pub mod registry;
#[cfg(feature = "serde")]
mod serde;
pub mod subtag;
pub mod tag;

/// The examples of the README, compiled and run with the doc tests. They use the macros and the bundled registry, so they run only with both features.
#[cfg(all(doctest, feature = "bundled-registry", feature = "macros"))]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
