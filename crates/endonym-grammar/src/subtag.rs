//! Single subtags of RFC 5646 section 2.1.
//!
//! # Validators
//!
//! Each validator accepts a text that is exactly one subtag of its kind, in any case, and reports the first defect of any other text.
//!
//! - [`language`]: a primary language subtag.
//! - [`extlang`]: an extended language subtag.
//! - [`script`]: a script subtag.
//! - [`region`]: a region subtag.
//! - [`variant`]: a variant subtag.
//! - [`singleton`]: the singleton that starts an extension.
//! - [`extension_subtag`]: a subtag of an extension.
//! - [`private_use_subtag`]: a subtag of private use.
//!
//! # Tokens
//!
//! - [`PRIVATE_USE_SINGLETON`]: `x`, the singleton that starts a private use section, for code that writes tags.

pub(crate) mod subtag_defect;
pub(crate) mod subtag_failure;
pub(crate) mod subtag_rule;
mod validator;

pub use subtag_rule::PRIVATE_USE_SINGLETON;
pub use validator::{extension_subtag, extlang, language, private_use_subtag, region, script, singleton, variant};
