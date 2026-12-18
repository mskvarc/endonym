//! The singleton that starts an extension.

use crate::{
    subtag::{subtag_text, subtag_value::subtag_value},
    tag::ParseError,
};
use derive_more::Display;
use endonym_grammar::subtag::singleton;
use tinystr::TinyAsciiStr;

/// The singleton that starts an extension (RFC 5646 section 2.2.6), which is an ASCII digit or an ASCII letter other than `x`, held in lowercase.
///
/// The value holds the case RFC 5646 section 2.1.1 recommends, so `a` and `A` are equal, as section 2.2.6 requires of singletons.
///
/// ```
/// use endonym::subtag::Singleton;
///
/// let singleton: Singleton = "U".parse()?;
/// assert_eq!(singleton.as_str(), "u");
/// assert_eq!(singleton, "u");
/// assert!("x".parse::<Singleton>().is_err());
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Display)]
pub struct Singleton(TinyAsciiStr<1>);

impl Singleton {
    /// `u`, the singleton of the Unicode locale extension (RFC 6067).
    #[cfg(feature = "registry")]
    pub(crate) const UNICODE: Singleton = Singleton::from_checked_character('u');

    /// `t`, the singleton of the transformed content extension (RFC 6497).
    #[cfg(feature = "registry")]
    pub(crate) const TRANSFORMED: Singleton = Singleton::from_checked_character('t');

    /// The singleton `text`, which the grammar has checked.
    pub(crate) const fn from_checked(text: &str) -> Singleton {
        Singleton(subtag_text::lowercase(text))
    }

    /// The singleton `character`, which the grammar has checked.
    pub(crate) const fn from_checked_character(character: char) -> Singleton {
        Singleton(subtag_text::lowercase_character(character))
    }

    /// The singleton in lowercase.
    #[must_use]
    pub const fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

subtag_value!(
    Singleton,
    singleton,
    ParseError,
    "extension singleton",
    "not exactly one ASCII letter or digit, or is `x`"
);

#[cfg(test)]
mod tests {
    use crate::{
        subtag::Singleton,
        tag::{Expected, ParseError, ParseErrorKind},
    };

    #[test]
    fn a_singleton_is_held_in_lowercase_and_equals_its_uppercase() -> Result<(), ParseError> {
        assert_eq!("A".parse::<Singleton>()?.as_str(), "a");
        assert_eq!("a".parse::<Singleton>()?, "A".parse::<Singleton>()?);
        assert_eq!("7".parse::<Singleton>()?.as_str(), "7");
        Ok(())
    }

    #[test]
    fn a_character_builds_the_same_singleton_as_its_text() -> Result<(), ParseError> {
        assert_eq!(Singleton::from_checked_character('T'), "t".parse::<Singleton>()?);
        Ok(())
    }

    #[test]
    fn x_and_longer_texts_are_refused() {
        for text in ["x", "X", "ab"] {
            assert!(
                matches!(text.parse::<Singleton>().map_err(|error| error.kind()), Err(ParseErrorKind::Misplaced { expected }) if expected.contains(Expected::Singleton) && expected.len() == 1),
                "{text}"
            );
        }
        assert_eq!("-".parse::<Singleton>().map_err(|error| error.kind()), Err(ParseErrorKind::EmptySubtag));
    }
}
