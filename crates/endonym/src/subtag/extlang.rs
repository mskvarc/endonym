//! The extended language subtag.

use crate::{
    subtag::{subtag_text, subtag_value::subtag_value},
    tag::ParseError,
};
use derive_more::Display;
use endonym_grammar::subtag::extlang;
use tinystr::TinyAsciiStr;

/// An extended language subtag (RFC 5646 section 2.2.2), such as the `yue` of `zh-yue-HK`, held in lowercase.
///
/// The value holds the case RFC 5646 section 2.1.1 recommends, so equality, ordering and hashing ignore the case the subtag was written in.
///
/// ```
/// use endonym::subtag::Extlang;
///
/// let extlang: Extlang = "YUE".parse()?;
/// assert_eq!(extlang.as_str(), "yue");
/// assert!("yu".parse::<Extlang>().is_err());
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Display)]
pub struct Extlang(TinyAsciiStr<3>);

impl Extlang {
    /// The extended language subtag `text`, which the grammar has checked.
    pub(crate) const fn from_checked(text: &str) -> Extlang {
        Extlang(subtag_text::lowercase(text))
    }

    /// The subtag in lowercase.
    #[must_use]
    pub const fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

subtag_value!(Extlang, extlang, ParseError, "extended language subtag", "not exactly three letters");

#[cfg(test)]
mod tests {
    use crate::{
        subtag::Extlang,
        tag::{ParseError, ParseErrorKind},
    };

    #[test]
    fn an_extended_language_subtag_is_held_in_lowercase() -> Result<(), ParseError> {
        assert_eq!("CMN".parse::<Extlang>()?.as_str(), "cmn");
        Ok(())
    }

    #[test]
    fn a_text_of_another_length_is_refused() {
        for text in ["cm", "cmnn"] {
            assert!(
                matches!(text.parse::<Extlang>().map_err(|error| error.kind()), Err(ParseErrorKind::Misplaced { .. })),
                "{text}"
            );
        }
    }
}
