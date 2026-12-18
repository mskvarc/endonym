//! The key of a `-u-` keyword.

use crate::{
    extension::UnicodeParseError,
    subtag::{subtag_text, subtag_value::subtag_value},
};
use derive_more::Display;
use endonym_grammar::extension::key;
use tinystr::TinyAsciiStr;

/// The key that starts a keyword of the `-u-` extension, such as the `ca` of `en-u-ca-gregory`, held in lowercase.
///
/// A key is a letter or a digit followed by a letter (`ukey = alphanum alpha`, Unicode Technical Standard #35 section 3.2). The value holds the lowercase that RFC 6067 section 2.1.1 makes canonical, so equality, ordering and hashing ignore the case the key was written in.
///
/// ```
/// use endonym::extension::Key;
///
/// let key: Key = "CA".parse()?;
/// assert_eq!(key.as_str(), "ca");
/// assert!("c1".parse::<Key>().is_err());
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Display)]
pub struct Key(TinyAsciiStr<2>);

impl Key {
    /// The key `text`, which the grammar has checked.
    pub(crate) const fn from_checked(text: &str) -> Key {
        Key(subtag_text::lowercase(text))
    }

    /// The key in lowercase.
    #[must_use]
    pub const fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

subtag_value!(Key, key, UnicodeParseError, "key", "not a letter or a digit followed by a letter");

#[cfg(test)]
mod tests {
    use crate::extension::{Key, UnicodeParseErrorKind};

    #[test]
    fn a_key_is_held_in_lowercase_and_equals_its_uppercase() -> anyhow::Result<()> {
        assert_eq!("CA".parse::<Key>()?.as_str(), "ca");
        assert_eq!("5A".parse::<Key>()?, "5a".parse::<Key>()?);
        Ok(())
    }

    #[test]
    fn a_text_that_is_not_a_key_is_refused() {
        for text in ["c1", "cal", "c", "ca-gregory"] {
            assert_eq!(
                text.parse::<Key>().map_err(|error| error.kind()),
                Err(UnicodeParseErrorKind::InvalidKey),
                "{text}"
            );
        }
        assert_eq!("".parse::<Key>().map_err(|error| error.kind()), Err(UnicodeParseErrorKind::Empty));
    }
}
