//! The variant subtag.

use crate::{
    subtag::{subtag_text, subtag_value::subtag_value},
    tag::ParseError,
};
use derive_more::Display;
use endonym_grammar::subtag::variant;
use tinystr::TinyAsciiStr;

/// A variant subtag (RFC 5646 section 2.2.5), such as `rozaj` or `1996`, held in lowercase.
///
/// The value holds the case RFC 5646 section 2.1.1 recommends, so equality, ordering and hashing ignore the case the subtag was written in.
///
/// ```
/// use endonym::subtag::Variant;
///
/// let variant: Variant = "ROZAJ".parse()?;
/// assert_eq!(variant.as_str(), "rozaj");
/// assert!("abcd".parse::<Variant>().is_err());
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Display)]
pub struct Variant(TinyAsciiStr<8>);

impl Variant {
    /// The variant subtag `text`, which the grammar has checked.
    pub(crate) const fn from_checked(text: &str) -> Variant {
        Variant(subtag_text::lowercase(text))
    }

    /// The subtag in lowercase.
    #[must_use]
    pub const fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

subtag_value!(
    Variant,
    variant,
    ParseError,
    "variant subtag",
    "neither five to eight letters and digits nor a digit followed by three"
);

#[cfg(test)]
mod tests {
    use crate::{
        subtag::Variant,
        tag::{Expected, ParseError, ParseErrorKind},
    };

    #[test]
    fn a_variant_is_held_in_lowercase() -> Result<(), ParseError> {
        for (text, held) in [("ROZAJ", "rozaj"), ("1996", "1996"), ("1ABC", "1abc"), ("ABCDEFGH", "abcdefgh")] {
            assert_eq!(text.parse::<Variant>()?.as_str(), held);
        }
        Ok(())
    }

    #[test]
    fn four_characters_starting_with_a_letter_and_other_lengths_are_refused() {
        for text in ["abcd", "123"] {
            assert!(
                matches!(text.parse::<Variant>().map_err(|error| error.kind()), Err(ParseErrorKind::Misplaced { expected }) if expected.contains(Expected::Variant) && expected.len() == 1),
                "{text}"
            );
        }
        assert_eq!("abcdefghi".parse::<Variant>().map_err(|error| error.kind()), Err(ParseErrorKind::SubtagTooLong));
    }
}
