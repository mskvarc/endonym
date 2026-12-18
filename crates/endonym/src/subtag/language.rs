//! The primary language subtag.

use crate::{
    subtag::{subtag_text, subtag_value::subtag_value},
    tag::ParseError,
};
use derive_more::Display;
use endonym_grammar::subtag::language;
use tinystr::TinyAsciiStr;

/// A primary language subtag (RFC 5646 section 2.2.1), such as `en`, `gsw` or `root`, held in lowercase.
///
/// The value holds the case RFC 5646 section 2.1.1 recommends, so equality, ordering and hashing ignore the case the subtag was written in.
///
/// ```
/// use endonym::subtag::Language;
///
/// let language: Language = "EN".parse()?;
/// assert_eq!(language.as_str(), "en");
/// assert_eq!(language, "en");
/// assert!("e".parse::<Language>().is_err());
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Display)]
pub struct Language(TinyAsciiStr<8>);

impl Language {
    /// The language subtag `text`, which the grammar has checked.
    pub(crate) const fn from_checked(text: &str) -> Language {
        Language(subtag_text::lowercase(text))
    }

    /// The subtag in lowercase.
    #[must_use]
    pub const fn as_str(&self) -> &str {
        self.0.as_str()
    }

    /// Whether the subtag lies in `qaa..qtz`, the range RFC 5646 section 2.2.1 reserves for private use.
    ///
    /// ```
    /// use endonym::subtag::Language;
    ///
    /// assert!("qaa".parse::<Language>()?.is_private_use());
    /// assert!(!"qua".parse::<Language>()?.is_private_use());
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn is_private_use(self) -> bool {
        matches!(self.0.as_utf8(), [b'q', b'a'..=b't', _])
    }

    /// Whether the subtag has four letters, a length RFC 5646 section 2.2.1 reserves for future standardization.
    ///
    /// ```
    /// use endonym::subtag::Language;
    ///
    /// assert!("root".parse::<Language>()?.is_reserved());
    /// assert!(!"de".parse::<Language>()?.is_reserved());
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn is_reserved(self) -> bool {
        self.0.len() == 4
    }
}

subtag_value!(
    Language,
    language,
    ParseError,
    "primary language subtag",
    "not exactly one primary language subtag"
);

#[cfg(test)]
mod tests {
    use crate::{
        subtag::Language,
        tag::{ParseError, ParseErrorKind},
    };

    #[test]
    fn a_language_of_two_to_eight_letters_is_held_in_lowercase() -> Result<(), ParseError> {
        for (text, held) in [("DE", "de"), ("Gsw", "gsw"), ("ROOT", "root"), ("abcdEFGH", "abcdefgh")] {
            assert_eq!(text.parse::<Language>()?.as_str(), held);
        }
        Ok(())
    }

    #[test]
    fn a_text_that_is_not_one_language_subtag_is_refused_where_its_defect_is() {
        let refused = |text: &str| text.parse::<Language>().map_err(|error| (error.offset(), error.kind()));
        assert!(matches!(refused("e"), Err((0, ParseErrorKind::Misplaced { .. }))));
        assert!(matches!(refused("zh-cmn"), Err((3, ParseErrorKind::Misplaced { .. }))));
        assert_eq!(refused("en_"), Err((2, ParseErrorKind::InvalidCharacter('_'))));
        assert_eq!(refused(""), Err((0, ParseErrorKind::Empty)));
    }

    #[test]
    fn only_qaa_to_qtz_is_private_use() -> Result<(), ParseError> {
        for text in ["qaa", "QTZ", "qmm"] {
            assert!(text.parse::<Language>()?.is_private_use(), "{text}");
        }
        for text in ["qua", "qa", "qaaa", "en"] {
            assert!(!text.parse::<Language>()?.is_private_use(), "{text}");
        }
        Ok(())
    }

    #[test]
    fn only_four_letters_are_reserved() -> Result<(), ParseError> {
        assert!("root".parse::<Language>()?.is_reserved());
        for text in ["en", "deu", "abcde"] {
            assert!(!text.parse::<Language>()?.is_reserved(), "{text}");
        }
        Ok(())
    }
}
