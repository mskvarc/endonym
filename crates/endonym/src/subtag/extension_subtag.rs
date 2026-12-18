//! The subtag of an extension.

use crate::{
    subtag::{subtag_text, subtag_value::subtag_value},
    tag::ParseError,
};
use derive_more::Display;
use endonym_grammar::subtag::extension_subtag;
use tinystr::TinyAsciiStr;

/// A subtag of an extension (RFC 5646 section 2.2.6), such as the `gregory` of `en-u-ca-gregory`, held in lowercase.
///
/// The value holds the case RFC 5646 section 2.1.1 recommends, so equality, ordering and hashing ignore the case the subtag was written in.
///
/// ```
/// use endonym::subtag::ExtensionSubtag;
///
/// let subtag: ExtensionSubtag = "Gregory".parse()?;
/// assert_eq!(subtag.as_str(), "gregory");
/// assert!("g".parse::<ExtensionSubtag>().is_err());
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Display)]
pub struct ExtensionSubtag(TinyAsciiStr<8>);

impl ExtensionSubtag {
    /// The extension subtag `text`, which the grammar has checked.
    pub(crate) const fn from_checked(text: &str) -> ExtensionSubtag {
        ExtensionSubtag(subtag_text::lowercase(text))
    }

    /// The subtag in lowercase.
    #[must_use]
    pub const fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

subtag_value!(
    ExtensionSubtag,
    extension_subtag,
    ParseError,
    "extension subtag",
    "not two to eight ASCII letters and digits"
);

#[cfg(test)]
mod tests {
    use crate::{
        subtag::ExtensionSubtag,
        tag::{Expected, ParseError, ParseErrorKind},
    };

    #[test]
    fn an_extension_subtag_is_held_in_lowercase() -> Result<(), ParseError> {
        assert_eq!("CA".parse::<ExtensionSubtag>()?.as_str(), "ca");
        assert_eq!("Gregory1".parse::<ExtensionSubtag>()?.as_str(), "gregory1");
        Ok(())
    }

    #[test]
    fn one_character_and_nine_are_refused() {
        for text in ["g", "7"] {
            assert!(
                matches!(text.parse::<ExtensionSubtag>().map_err(|error| error.kind()), Err(ParseErrorKind::Misplaced { expected }) if expected.contains(Expected::ExtensionSubtag) && expected.len() == 1),
                "{text}"
            );
        }
        assert_eq!(
            "abcdefghi".parse::<ExtensionSubtag>().map_err(|error| error.kind()),
            Err(ParseErrorKind::SubtagTooLong)
        );
    }
}
