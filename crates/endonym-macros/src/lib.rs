//! Compile-time checked BCP 47 language tags and language ranges for `endonym`.
//!
//! Depend on `endonym` rather than on this crate. `endonym` re-exports [`tag!`], [`basic_range!`] and [`extended_range!`] from its root, where they are documented with examples.

#[cfg(test)]
mod expansion_reader;
#[cfg(test)]
mod generator;
mod range_expansion;
mod string_literal;
mod tag_expansion;

use proc_macro::TokenStream;

/// Accepts exactly the texts that `LanguageTag::parse` accepts.
#[proc_macro]
pub fn tag(input: TokenStream) -> TokenStream {
    tag_expansion::expand(input.into()).into()
}

/// Accepts exactly the texts that `BasicRange::parse` accepts.
#[proc_macro]
pub fn basic_range(input: TokenStream) -> TokenStream {
    range_expansion::expand_basic(input.into()).into()
}

/// Accepts exactly the texts that `ExtendedRange::parse` accepts.
#[proc_macro]
pub fn extended_range(input: TokenStream) -> TokenStream {
    range_expansion::expand_extended(input.into()).into()
}
