//! Single subtags of RFC 5646 section 2.2 as typed values.
//!
//! Each value is `Copy`, holds its subtag in the case RFC 5646 section 2.1.1 recommends, and so compares, orders and hashes regardless of the case it was written in. Each parses from a text that is exactly one subtag of its kind, in any case, and equals a text that spells it in any case.
//!
//! # Values
//!
//! - [`Language`]: the primary language, such as `en`.
//! - [`Extlang`]: an extended language, such as the `yue` of `zh-yue-HK`.
//! - [`Script`]: the script, such as `Latn`.
//! - [`Region`]: the region, such as `US` or `419`.
//! - [`Variant`]: a variant, such as `rozaj` or `1996`.
//! - [`Singleton`]: the singleton that starts an extension, such as `u`.
//! - [`ExtensionSubtag`]: a subtag of an extension, such as `gregory`.
//! - [`PrivateUseSubtag`]: a subtag of a private use section, such as `phonebk`.
//!
//! # Runs of subtags
//!
//! - [`Subtags`]: the subtags of one component, such as the variants of a tag or the types of a keyword, as typed values.

mod extension_subtag;
mod extlang;
mod language;
mod private_use_subtag;
mod region;
mod script;
mod singleton;
pub(crate) mod subtag_text;
pub(crate) mod subtag_value;
pub(crate) mod subtags;
mod variant;

pub use extension_subtag::ExtensionSubtag;
pub use extlang::Extlang;
pub use language::Language;
pub use private_use_subtag::PrivateUseSubtag;
pub use region::Region;
pub use script::Script;
pub use singleton::Singleton;
pub use subtags::Subtags;
pub use variant::Variant;
