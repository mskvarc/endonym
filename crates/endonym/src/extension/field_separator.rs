//! The separator that starts a `-t-` field.

use crate::{
    extension::TransformedParseError,
    subtag::{subtag_text, subtag_value::subtag_value},
};
use derive_more::Display;
use endonym_grammar::extension::field_separator;
use tinystr::TinyAsciiStr;

/// The separator that starts a field of the `-t-` extension, such as the `m0` of `ja-t-it-m0-ungegn`, held in lowercase.
///
/// A field separator is a letter followed by a digit (`fsep = ALPHA DIGIT`, RFC 6497 section 2.2). The value holds the lowercase that RFC 6497 section 2.3 makes canonical, so equality, ordering and hashing ignore the case the separator was written in.
///
/// ```
/// use endonym::extension::FieldSeparator;
///
/// let separator: FieldSeparator = "M0".parse()?;
/// assert_eq!(separator.as_str(), "m0");
/// assert!("0m".parse::<FieldSeparator>().is_err());
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Display)]
pub struct FieldSeparator(TinyAsciiStr<2>);

impl FieldSeparator {
    /// The field separator `text`, which the grammar has checked.
    pub(crate) const fn from_checked(text: &str) -> FieldSeparator {
        FieldSeparator(subtag_text::lowercase(text))
    }

    /// The separator in lowercase.
    #[must_use]
    pub const fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

subtag_value!(
    FieldSeparator,
    field_separator,
    TransformedParseError,
    "field separator",
    "not a letter followed by a digit"
);

#[cfg(test)]
mod tests {
    use crate::extension::{FieldSeparator, TransformedParseErrorKind};

    #[test]
    fn a_field_separator_is_held_in_lowercase_and_equals_its_uppercase() -> anyhow::Result<()> {
        assert_eq!("H0".parse::<FieldSeparator>()?.as_str(), "h0");
        assert_eq!("M0".parse::<FieldSeparator>()?, "m0".parse::<FieldSeparator>()?);
        Ok(())
    }

    #[test]
    fn a_text_that_is_not_a_field_separator_is_refused() {
        for text in ["0m", "mm", "m00", "m0-abc"] {
            assert_eq!(
                text.parse::<FieldSeparator>().map_err(|error| error.kind()),
                Err(TransformedParseErrorKind::InvalidFieldSeparator),
                "{text}"
            );
        }
    }
}
