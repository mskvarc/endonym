//! The IANA Language Subtag Registry (RFC 5646 section 3.1) with its records, the validity of tags against it (section 2.2.9), the advice it gives on them, and the canonical and extlang forms of tags (section 4.5).
#![doc = ""]
#![cfg_attr(
    feature = "bundled-registry",
    doc = "With the `bundled-registry` feature, the registry the crate was built with is compiled in as [`BundledRegistry`](struct@BundledRegistry); a newer one is loaded at runtime from its text as an [`OwnedRegistry`]. Both are read through [`SubtagRegistry`], so every check works alike on either."
)]
#![cfg_attr(
    not(feature = "bundled-registry"),
    doc = "With the `bundled-registry` feature, the registry the crate was built with is compiled in as `BundledRegistry`; a newer one is loaded at runtime from its text as an [`OwnedRegistry`]. Both are read through [`SubtagRegistry`], so every check works alike on either."
)]
//!
//! # Registries
//!
//! - [`SubtagRegistry`]: the records of a registry, listed by type and looked up by subtag or tag.
#![cfg_attr(
    feature = "bundled-registry",
    doc = "- [`BundledRegistry`](struct@BundledRegistry): the registry of File-Date 2026-11-30, as static tables, with the `bundled-registry` feature."
)]
#![cfg_attr(
    not(feature = "bundled-registry"),
    doc = "- `BundledRegistry`: the registry of File-Date 2026-11-30, as static tables, with the `bundled-registry` feature."
)]
//! - [`OwnedRegistry`]: a registry loaded from its text, failing with a [`LoadError`] that names the [`FieldName`] of a defect, or a record-jar [`ParseError`] of a [`ParseErrorKind`].
//!
//! # Records
//!
//! - [`LanguageRecord`], [`ExtlangRecord`], [`ScriptRecord`], [`RegionRecord`] and [`VariantRecord`]: the subtag records, each registering a subtag or a [`SubtagRange`].
//! - [`WholeTagRecord`]: the grandfathered and redundant tag records.
//! - [`Scope`]: the kind of language code of a language or extended language record.
//! - [`Date`]: the day a record was added or deprecated, and the registry's `File-Date`.
#![cfg_attr(
    feature = "registry-descriptions",
    doc = "- [`TextFields`](struct@TextFields): the descriptions and comments of a record, with the `registry-descriptions` feature."
)]
#![cfg_attr(
    not(feature = "registry-descriptions"),
    doc = "- `TextFields`: the descriptions and comments of a record, with the `registry-descriptions` feature."
)]
//!
//! # Checks
//!
//! - [`validate`]: whether a tag is valid as of the registry's date, failing with a [`ValidityError`].
//! - [`advise`]: what RFC 5646 recommends against in a tag, as [`Advice`].
//! - [`Subtag`]: a subtag of one of the five types the registry records, as errors and advice name it.
//!
//! # Forms
//!
//! - [`canonical_form`]: a tag with the registry's preferred values in place, failing with a [`CanonicalFormError`].
//! - [`extlang_form`]: the canonical form with the prefix of an extended language written before it.

mod advice;
#[cfg(feature = "bundled-registry")]
mod bundled_registry;
mod canonical_form;
mod date;
mod extension_form;
mod extlang_form;
mod extlang_record;
mod field_name;
mod field_value;
#[cfg(feature = "bundled-registry")]
mod generated;
mod language_fields;
mod language_record;
mod load_error;
mod lookup_order;
mod owned_registry;
mod prefix_match;
mod record_reader;
mod record_text;
mod record_type;
mod region_record;
mod registration;
mod scope;
mod script_record;
mod subtag;
mod subtag_range;
mod subtag_registry;
mod subtag_value;
#[cfg(feature = "bundled-registry")]
mod table_row;
mod validity;
mod variant_record;
mod whole_tag_record;

pub use advice::{Advice, advise};
#[cfg(feature = "bundled-registry")]
pub use bundled_registry::BundledRegistry;
pub use canonical_form::{CanonicalFormError, canonical_form};
pub use date::Date;
pub use endonym_grammar::record_jar::{ParseError, ParseErrorKind};
pub use extlang_form::extlang_form;
pub use extlang_record::ExtlangRecord;
pub use field_name::FieldName;
pub use language_record::LanguageRecord;
pub use load_error::LoadError;
pub use owned_registry::OwnedRegistry;
#[cfg(feature = "registry-descriptions")]
pub use record_text::TextFields;
pub use region_record::RegionRecord;
pub use scope::Scope;
pub use script_record::ScriptRecord;
pub use subtag::Subtag;
pub use subtag_range::SubtagRange;
pub use subtag_registry::SubtagRegistry;
pub use validity::{ValidityError, validate};
pub use variant_record::VariantRecord;
pub use whole_tag_record::WholeTagRecord;
