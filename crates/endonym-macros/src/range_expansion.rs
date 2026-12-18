//! The expansions of `basic_range!` and `extended_range!`, which build the range a literal spells once the grammar has checked it at compile time.

use crate::string_literal::string_literal;
use endonym_grammar::range::{ParseError, parse_basic_range, parse_extended_range};
use proc_macro2::TokenStream;
use quote::quote;
use syn::Error;

/// Expands `basic_range!(input)` to a call of the hidden constructor of `endonym::range::BasicRange<&'static str>` with the literal, or to a compile error.
pub(crate) fn expand_basic(input: TokenStream) -> TokenStream {
    range(
        input,
        parse_basic_range,
        "basic language range",
        "\"de-CH\"",
        &quote!(::endonym::range::BasicRange),
    )
    .unwrap_or_else(Error::into_compile_error)
}

/// Expands `extended_range!(input)` to a call of the hidden constructor of `endonym::range::ExtendedRange<&'static str>` with the literal, or to a compile error.
pub(crate) fn expand_extended(input: TokenStream) -> TokenStream {
    range(
        input,
        parse_extended_range,
        "extended language range",
        "\"de-*-CH\"",
        &quote!(::endonym::range::ExtendedRange),
    )
    .unwrap_or_else(Error::into_compile_error)
}

/// The call that builds the range of type `range_type` the literal of `input` spells, once `check`, the grammar's rule for a `description`, accepts its text.
///
/// # Errors
///
/// An [`Error`] when `input` is not one string literal (`example` shows one), or spanned on the literal and carrying the parse error's message when `check` refuses its text.
fn range(
    input: TokenStream,
    check: fn(&str) -> Result<(), ParseError>,
    description: &str,
    example: &str,
    range_type: &TokenStream,
) -> Result<TokenStream, Error> {
    let literal = string_literal(input, example)?;
    check(&literal.value()).map_err(|error| Error::new(literal.span(), format!("not a well-formed {description}: {error}")))?;
    let text = literal.token();
    Ok(quote!(#range_type::from_macro(#text)))
}

#[cfg(test)]
mod tests {
    use crate::{
        expansion_reader::{Expansion, property_outcome, read, string_of},
        generator::{basic_range, extended_range, near_range},
        range_expansion::{expand_basic, expand_extended},
    };
    use anyhow::{bail, ensure};
    use endonym_grammar::range::{parse_basic_range, parse_extended_range};
    use proc_macro2::{Span, TokenStream};
    use proptest::prelude::*;
    use quote::quote;
    use syn::LitStr;

    /// The text a range expansion of `text` builds its range from, through the constructor `function`, or the message it refuses `text` with.
    fn expansion_of(expand: fn(TokenStream) -> TokenStream, function: &str, text: &str) -> anyhow::Result<Result<String, String>> {
        let literal = LitStr::new(text, Span::call_site());
        match read(expand(quote!(#literal)))? {
            Expansion::Call { function: called, arguments } => {
                ensure!(called == function, "{called} called");
                let [text] = arguments.as_slice() else {
                    bail!("{} arguments", arguments.len());
                };
                Ok(Ok(string_of(text)?))
            }
            Expansion::Refusal(message) => Ok(Err(message)),
        }
    }

    /// Both range expansions build the range of `text`, or refuse it with the parse's error.
    fn check(text: &str) -> anyhow::Result<()> {
        let basic = expansion_of(expand_basic, "::endonym::range::BasicRange::from_macro", text)?;
        let expected = parse_basic_range(text)
            .map(|()| text.to_owned())
            .map_err(|error| format!("not a well-formed basic language range: {error}"));
        ensure!(basic == expected, "{text:?} expands to {basic:?} as a basic range, not {expected:?}");
        let extended = expansion_of(expand_extended, "::endonym::range::ExtendedRange::from_macro", text)?;
        let expected = parse_extended_range(text)
            .map(|()| text.to_owned())
            .map_err(|error| format!("not a well-formed extended language range: {error}"));
        ensure!(extended == expected, "{text:?} expands to {extended:?} as an extended range, not {expected:?}");
        Ok(())
    }

    proptest! {
        #[test]
        fn a_generated_range_expands_to_its_text(text in prop_oneof![basic_range(), extended_range()]) {
            property_outcome(check(&text))?;
            prop_assert!(parse_extended_range(&text).is_ok());
        }

        #[test]
        fn a_text_is_refused_exactly_when_the_parse_refuses_it_and_with_its_message(text in near_range()) {
            property_outcome(check(&text))?;
        }
    }

    #[test]
    fn the_ranges_of_rfc_4647_expand_to_their_text_or_are_refused() -> anyhow::Result<()> {
        for text in [
            "*",
            "de",
            "de-a",
            "de-1996",
            "de-*-DE",
            "*-GB",
            "en-*",
            "*-*",
            "de-*-DE-1996",
            "",
            "de-",
            "1de",
            "de-abcdefghi",
            "de_DE",
            "e*",
            "de-*x",
        ] {
            check(text)?;
        }
        Ok(())
    }

    #[test]
    fn an_argument_other_than_one_string_literal_is_refused() -> anyhow::Result<()> {
        for (expand, example) in [(expand_basic as fn(TokenStream) -> TokenStream, "\"de-CH\""), (expand_extended, "\"de-*-CH\"")] {
            let Expansion::Refusal(message) = read(expand(quote!(RANGE)))? else {
                bail!("accepted");
            };
            assert_eq!(message, format!("expected one string literal, such as `{example}`"));
        }
        Ok(())
    }
}
