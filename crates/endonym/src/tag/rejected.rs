//! A text refused as a language tag or range, returned to the caller with the reason.

use crate::tag::ParseError;
use core::{error::Error, fmt};

/// A text that [`LanguageTag::parse`](crate::tag::LanguageTag::parse), [`BasicRange::parse`](crate::range::BasicRange::parse) or [`ExtendedRange::parse`](crate::range::ExtendedRange::parse) refused, returned with the error `E` that says why, so an owned input is not lost.
///
/// The error is a tag's [`ParseError`] by default, and a range's [`range::ParseError`](crate::range::ParseError) for a range. `Display` shows the error alone; a message for a reader of the input can add the text, as `format!("{rejected} in {:?}", rejected.input())` does.
///
/// ```
/// use endonym::tag::{LanguageTag, ParseErrorKind};
///
/// let rejected = LanguageTag::parse(String::from("en_US")).err();
/// assert_eq!(
///     rejected.as_ref().map(|rejected| rejected.error().kind()),
///     Some(ParseErrorKind::InvalidCharacter('_'))
/// );
/// assert_eq!(
///     rejected.map(|rejected| rejected.into_input()),
///     Some(String::from("en_US"))
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rejected<S, E = ParseError> {
    /// The text as given.
    input: S,
    /// Why the text was refused.
    error: E,
}

impl<S, E: fmt::Display> fmt::Display for Rejected<S, E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.error, formatter)
    }
}

impl<S: fmt::Debug, E: fmt::Debug + fmt::Display> Error for Rejected<S, E> {}

impl<S, E> Rejected<S, E> {
    /// The text `input`, refused for `error`.
    pub(crate) const fn new(input: S, error: E) -> Rejected<S, E> {
        Rejected { input, error }
    }

    /// The text as given.
    #[must_use]
    pub const fn input(&self) -> &S {
        &self.input
    }

    /// The text as given, returned to the caller.
    #[must_use]
    pub fn into_input(self) -> S {
        self.input
    }
}

impl<S, E: Copy> Rejected<S, E> {
    /// Why the text was refused, given as its first defect and its byte offset.
    #[must_use]
    pub const fn error(&self) -> E {
        self.error
    }
}

#[cfg(test)]
mod tests {
    use crate::tag::{LanguageTag, ParseErrorKind};
    use alloc::string::{String, ToString};

    #[test]
    fn a_refused_owned_input_is_returned_with_its_error() {
        let rejected = LanguageTag::parse(String::from("en_US")).err();
        assert_eq!(rejected.as_ref().map(|rejected| rejected.input().as_str()), Some("en_US"));
        assert_eq!(
            rejected.as_ref().map(|rejected| (rejected.error().offset(), rejected.error().kind())),
            Some((2, ParseErrorKind::InvalidCharacter('_')))
        );
        assert_eq!(
            rejected.map(|rejected| rejected.to_string()),
            Some("invalid character '_' at byte 2".to_string())
        );
    }
}
