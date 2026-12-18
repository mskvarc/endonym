//! The expansion of `tag!`, which builds the tag its literal spells from the layout a compile-time parse computes.

use crate::string_literal::string_literal;
use endonym_grammar::tag::{SubtagUniqueness, TagKind, parse_language_tag};
use proc_macro2::{Ident, Span, TokenStream};
use quote::quote;
use syn::Error;

/// Expands `tag!(input)` to a call of the hidden constructor of `endonym::tag::LanguageTag<&'static str>` with the literal and the parts of the layout parsed from it, or to a compile error.
pub(crate) fn expand(input: TokenStream) -> TokenStream {
    tag(input).unwrap_or_else(Error::into_compile_error)
}

/// The call that builds the tag the literal of `input` spells.
///
/// # Errors
///
/// An [`Error`] when `input` is not one string literal, or spanned on the literal and carrying the parse error's message when its text is not a well-formed tag.
fn tag(input: TokenStream) -> Result<TokenStream, Error> {
    let literal = string_literal(input, "\"en-GB\"")?;
    let layout = parse_language_tag(&literal.value()).map_err(|error| Error::new(literal.span(), format!("not a well-formed language tag: {error}")))?;
    let text = literal.token();
    let kind = kind(layout.kind());
    let ends = layout.ends();
    let uniqueness = uniqueness(layout.uniqueness());
    Ok(quote! {
        ::endonym::tag::LanguageTag::from_macro(#text, #kind, [#(#ends),*], #uniqueness)
    })
}

/// The expression of `kind`, through the `TagKind` and `Grandfathered` that `endonym::tag` re-exports.
fn kind(kind: TagKind) -> TokenStream {
    match kind {
        TagKind::Normal => quote!(::endonym::tag::TagKind::Normal),
        TagKind::PrivateUse => quote!(::endonym::tag::TagKind::PrivateUse),
        TagKind::Grandfathered(tag) => {
            // The derived `Debug` of a unit variant writes the variant's name.
            let variant = Ident::new(&format!("{tag:?}"), Span::call_site());
            quote!(::endonym::tag::TagKind::Grandfathered(::endonym::tag::Grandfathered::#variant))
        }
    }
}

/// The expression of `uniqueness`, through the `SubtagUniqueness` that `endonym::tag` re-exports.
fn uniqueness(uniqueness: SubtagUniqueness) -> TokenStream {
    match uniqueness {
        SubtagUniqueness::Unique => quote!(::endonym::tag::SubtagUniqueness::Unique),
        SubtagUniqueness::Duplicated => quote!(::endonym::tag::SubtagUniqueness::Duplicated),
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        expansion_reader::{Expansion, path_of, property_outcome, read, string_of, tokens},
        generator::{near_tag, tag},
        tag_expansion::expand,
    };
    use anyhow::{anyhow, bail, ensure};
    use endonym_grammar::tag::{Grandfathered, Layout, SubtagUniqueness, TagKind, parse_language_tag};
    use proc_macro2::Span;
    use proptest::prelude::*;
    use quote::quote;
    use syn::{Expr, Lit, LitStr};

    /// The text and layout the expansion of `tag!` on `text` builds its tag from, or the message it refuses `text` with.
    fn expansion_of(text: &str) -> anyhow::Result<Result<(String, Layout), String>> {
        let literal = LitStr::new(text, Span::call_site());
        match read(expand(quote!(#literal)))? {
            Expansion::Call { function, arguments } => {
                ensure!(function == "::endonym::tag::LanguageTag::from_macro", "{function} called");
                let [text, kind, ends, uniqueness] = arguments.as_slice() else {
                    bail!("{} arguments", arguments.len());
                };
                let layout = Layout::from_parts(kind_of(kind)?, ends_of(ends)?, uniqueness_of(uniqueness)?);
                Ok(Ok((string_of(text)?, layout)))
            }
            Expansion::Refusal(message) => Ok(Err(message)),
        }
    }

    /// The tag kind an argument of the expansion names.
    fn kind_of(argument: &Expr) -> anyhow::Result<TagKind> {
        if let Expr::Call(call) = argument {
            ensure!(path_of(&call.func)? == "::endonym::tag::TagKind::Grandfathered", "not a tag kind");
            ensure!(call.args.len() == 1, "{} grandfathered tags", call.args.len());
            let variant = call.args.first().ok_or_else(|| anyhow!("no grandfathered tag"))?;
            let variant = path_of(variant)?;
            let name = variant
                .strip_prefix("::endonym::tag::Grandfathered::")
                .ok_or_else(|| anyhow!("{variant} is no grandfathered tag"))?;
            let tag = Grandfathered::ALL.into_iter().find(|tag| format!("{tag:?}") == name);
            return tag.map(TagKind::Grandfathered).ok_or_else(|| anyhow!("{name} is no grandfathered tag"));
        }
        match path_of(argument)?.as_str() {
            "::endonym::tag::TagKind::Normal" => Ok(TagKind::Normal),
            "::endonym::tag::TagKind::PrivateUse" => Ok(TagKind::PrivateUse),
            other => bail!("{other} is no tag kind"),
        }
    }

    /// The component ends an argument of the expansion lists.
    fn ends_of(argument: &Expr) -> anyhow::Result<[u16; 6]> {
        let Expr::Array(array) = argument else {
            bail!("the ends are no array");
        };
        let ends = array
            .elems
            .iter()
            .map(|element| {
                if let Expr::Lit(literal) = element
                    && let Lit::Int(end) = &literal.lit
                {
                    Ok(end.base10_parse::<u16>()?)
                } else {
                    bail!("an end that is no integer")
                }
            })
            .collect::<anyhow::Result<Vec<u16>>>()?;
        <[u16; 6]>::try_from(ends).map_err(|ends| anyhow!("{} ends", ends.len()))
    }

    /// The uniqueness an argument of the expansion names.
    fn uniqueness_of(argument: &Expr) -> anyhow::Result<SubtagUniqueness> {
        match path_of(argument)?.as_str() {
            "::endonym::tag::SubtagUniqueness::Unique" => Ok(SubtagUniqueness::Unique),
            "::endonym::tag::SubtagUniqueness::Duplicated" => Ok(SubtagUniqueness::Duplicated),
            other => bail!("{other} is no uniqueness"),
        }
    }

    /// The expansion builds the tag of `text` from the parse's layout, or refuses `text` with the parse's error.
    fn check(text: &str) -> anyhow::Result<()> {
        let expected = parse_language_tag(text)
            .map(|layout| (text.to_owned(), layout))
            .map_err(|error| format!("not a well-formed language tag: {error}"));
        let expansion = expansion_of(text)?;
        ensure!(expansion == expected, "{text:?} expands to {expansion:?}, not {expected:?}");
        Ok(())
    }

    proptest! {
        #[test]
        fn a_generated_tag_expands_to_its_text_and_the_layout_its_parse_computes(text in tag()) {
            property_outcome(check(&text))?;
            prop_assert!(parse_language_tag(&text).is_ok());
        }

        #[test]
        fn a_text_is_refused_exactly_when_the_parse_refuses_it_and_with_its_message(text in near_tag()) {
            property_outcome(check(&text))?;
        }
    }

    #[test]
    fn the_examples_of_rfc_5646_appendix_a_expand_to_their_parse() -> anyhow::Result<()> {
        for text in [
            "de",
            "i-enochian",
            "zh-Hant",
            "zh-cmn-Hans-CN",
            "yue-HK",
            "sr-Latn-RS",
            "sl-rozaj-biske",
            "de-CH-1901",
            "hy-Latn-IT-arevela",
            "es-419",
            "az-Arab-x-AZE-derbend",
            "x-whatever",
            "qaa-Qaaa-QM-x-southern",
            "en-US-u-islamcal",
            "zh-CN-a-myext-x-private",
            "en-a-myext-b-another",
            "ar-a-aaa-b-bbb-a-ccc",
            "de-419-DE",
            "a-DE",
        ] {
            check(text)?;
        }
        Ok(())
    }

    #[test]
    fn every_grandfathered_tag_expands_to_its_own_kind() -> anyhow::Result<()> {
        for tag in Grandfathered::ALL {
            let (_, layout) = expansion_of(tag.as_str())?.map_err(|message| anyhow!(message))?;
            assert_eq!(layout.kind(), TagKind::Grandfathered(tag));
        }
        Ok(())
    }

    #[test]
    fn the_expansion_writes_the_literal_as_given() -> anyhow::Result<()> {
        let Expansion::Call { arguments, .. } = read(expand(tokens(r#"r"EN-gb""#)?))? else {
            bail!("refused");
        };
        let Some(Expr::Lit(literal)) = arguments.first() else {
            bail!("no literal");
        };
        let Lit::Str(text) = &literal.lit else {
            bail!("no string literal");
        };
        assert_eq!(text.token().to_string(), r#"r"EN-gb""#);
        Ok(())
    }

    #[test]
    fn an_argument_other_than_one_string_literal_is_refused() -> anyhow::Result<()> {
        let Expansion::Refusal(message) = read(expand(quote!(name)))? else {
            bail!("accepted");
        };
        assert_eq!(message, "expected one string literal, such as `\"en-GB\"`");
        Ok(())
    }
}
