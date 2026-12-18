//! The script subtag.

use crate::{
    subtag::{subtag_text, subtag_value::subtag_value},
    tag::ParseError,
};
use derive_more::Display;
use endonym_grammar::subtag::script;
use tinystr::TinyAsciiStr;

/// A script subtag (RFC 5646 section 2.2.3), such as `Latn` or `Hant`, held in titlecase.
///
/// The value holds the case RFC 5646 section 2.1.1 recommends, so equality, ordering and hashing ignore the case the subtag was written in.
///
/// ```
/// use endonym::subtag::Script;
///
/// let script: Script = "latn".parse()?;
/// assert_eq!(script.as_str(), "Latn");
/// assert!("Lat".parse::<Script>().is_err());
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Display)]
pub struct Script(TinyAsciiStr<4>);

impl Script {
    /// The script subtag `text`, which the grammar has checked.
    pub(crate) const fn from_checked(text: &str) -> Script {
        Script(subtag_text::titlecase(text))
    }

    /// The subtag in titlecase.
    #[must_use]
    pub const fn as_str(&self) -> &str {
        self.0.as_str()
    }

    /// Whether the subtag lies in `Qaaa..Qabx`, the range RFC 5646 section 2.2.3 reserves for private use.
    ///
    /// ```
    /// use endonym::subtag::Script;
    ///
    /// assert!("Qaaa".parse::<Script>()?.is_private_use());
    /// assert!(!"Latn".parse::<Script>()?.is_private_use());
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn is_private_use(self) -> bool {
        matches!(self.0.as_utf8(), [b'Q', b'a', b'a', b'a'..=b'z'] | [b'Q', b'a', b'b', b'a'..=b'x'])
    }
}

subtag_value!(Script, script, ParseError, "script subtag", "not exactly four letters");

#[cfg(test)]
mod tests {
    use crate::{
        subtag::Script,
        tag::{Expected, ParseError, ParseErrorKind},
    };

    #[test]
    fn a_script_is_held_in_titlecase() -> Result<(), ParseError> {
        for text in ["LATN", "latn", "lAtN"] {
            assert_eq!(text.parse::<Script>()?.as_str(), "Latn", "{text}");
        }
        Ok(())
    }

    #[test]
    fn a_text_of_another_shape_is_refused() {
        for text in ["Lat", "Latin", "La1n"] {
            assert!(
                matches!(text.parse::<Script>().map_err(|error| error.kind()), Err(ParseErrorKind::Misplaced { expected }) if expected.contains(Expected::Script) && expected.len() == 1),
                "{text}"
            );
        }
        assert_eq!("".parse::<Script>().map_err(|error| error.kind()), Err(ParseErrorKind::Empty));
    }

    #[test]
    fn only_qaaa_to_qabx_is_private_use() -> Result<(), ParseError> {
        for text in ["Qaaa", "qaaz", "QABA", "Qabx"] {
            assert!(text.parse::<Script>()?.is_private_use(), "{text}");
        }
        for text in ["Qaby", "Qaca", "Latn", "Zzzz"] {
            assert!(!text.parse::<Script>()?.is_private_use(), "{text}");
        }
        Ok(())
    }
}
