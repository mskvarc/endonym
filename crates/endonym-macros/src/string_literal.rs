//! The one string literal each macro takes as its argument.

use proc_macro2::TokenStream;
use syn::{Error, LitStr};

/// The string literal that is the whole of `input`, without a suffix.
///
/// # Errors
///
/// An [`Error`] spanned on the first token that is not that literal, asking for one string literal such as `example`; or spanned on the literal when it carries a suffix, naming the suffix.
pub(crate) fn string_literal(input: TokenStream, example: &str) -> Result<LitStr, Error> {
    let literal: LitStr = syn::parse2(input).map_err(|error| Error::new(error.span(), format!("expected one string literal, such as `{example}`")))?;
    match literal.suffix() {
        "" => Ok(literal),
        suffix => Err(Error::new(literal.span(), format!("unexpected suffix `{suffix}` on the string literal"))),
    }
}

#[cfg(test)]
mod tests {
    use crate::{expansion_reader::tokens, string_literal::string_literal};

    /// The message `string_literal` refuses `input` with, if it does.
    fn refusal(input: &str) -> anyhow::Result<Option<String>> {
        Ok(string_literal(tokens(input)?, "\"en-GB\"").err().map(|error| error.to_string()))
    }

    #[test]
    fn one_string_literal_is_read_with_its_escapes_resolved() -> anyhow::Result<()> {
        for input in [r#""en-GB""#, r#"r"en-GB""#, r##"r#"en-GB"#"##, r#""en\x2DGB""#, r#""en\u{2D}GB""#] {
            assert_eq!(string_literal(tokens(input)?, "\"en-GB\"")?.value(), "en-GB", "{input}");
        }
        Ok(())
    }

    #[test]
    fn anything_but_one_string_literal_asks_for_one() -> anyhow::Result<()> {
        let asked = Some("expected one string literal, such as `\"en-GB\"`".to_owned());
        for input in [
            "",
            "name",
            "\"en\", \"GB\"",
            "\"en\" \"GB\"",
            "b\"en\"",
            "'e'",
            "42",
            "concat!(\"en\", \"-GB\")",
            "(\"en-GB\")",
        ] {
            assert_eq!(refusal(input)?, asked, "{input}");
        }
        Ok(())
    }

    #[test]
    fn a_suffix_on_the_literal_is_named() -> anyhow::Result<()> {
        assert_eq!(refusal("\"en-GB\"suffix")?, Some("unexpected suffix `suffix` on the string literal".to_owned()));
        Ok(())
    }
}
