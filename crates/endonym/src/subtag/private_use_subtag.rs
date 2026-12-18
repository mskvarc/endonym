//! The subtag of a private use section.

use crate::{
    subtag::{subtag_text, subtag_value::subtag_value},
    tag::ParseError,
};
use derive_more::Display;
use endonym_grammar::subtag::private_use_subtag;
use tinystr::TinyAsciiStr;

/// A subtag of a private use section (RFC 5646 section 2.2.7), such as the `phonebk` of `de-CH-x-phonebk`, held in lowercase.
///
/// The value holds the case RFC 5646 section 2.1.1 recommends, so equality, ordering and hashing ignore the case the subtag was written in.
///
/// ```
/// use endonym::subtag::PrivateUseSubtag;
///
/// let subtag: PrivateUseSubtag = "AZE".parse()?;
/// assert_eq!(subtag.as_str(), "aze");
/// assert!("phone_bk".parse::<PrivateUseSubtag>().is_err());
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Display)]
pub struct PrivateUseSubtag(TinyAsciiStr<8>);

impl PrivateUseSubtag {
    /// The private use subtag `text`, which the grammar has checked.
    pub(crate) const fn from_checked(text: &str) -> PrivateUseSubtag {
        PrivateUseSubtag(subtag_text::lowercase(text))
    }

    /// The subtag in lowercase.
    #[must_use]
    pub const fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

subtag_value!(
    PrivateUseSubtag,
    private_use_subtag,
    ParseError,
    "private use subtag",
    "not one to eight ASCII letters and digits"
);

#[cfg(test)]
mod tests {
    use crate::{
        subtag::PrivateUseSubtag,
        tag::{ParseError, ParseErrorKind},
    };

    #[test]
    fn a_private_use_subtag_of_one_to_eight_characters_is_held_in_lowercase() -> Result<(), ParseError> {
        assert_eq!("A".parse::<PrivateUseSubtag>()?.as_str(), "a");
        assert_eq!("Derbend".parse::<PrivateUseSubtag>()?.as_str(), "derbend");
        Ok(())
    }

    #[test]
    fn nine_characters_and_other_characters_are_refused() {
        let refusal = |text: &str| text.parse::<PrivateUseSubtag>().map_err(|error| (error.offset(), error.kind()));
        assert_eq!(refusal("abcdefghi"), Err((0, ParseErrorKind::SubtagTooLong)));
        assert_eq!(refusal("phone_bk"), Err((5, ParseErrorKind::InvalidCharacter('_'))));
        assert_eq!(refusal(""), Err((0, ParseErrorKind::Empty)));
    }
}
