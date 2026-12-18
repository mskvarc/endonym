//! The productions of RFC 4647 sections 2.1 and 2.2, the entry points that check a whole range with them, and the subtag classes matching tells apart.

use crate::{
    Input,
    core_rules::{is_alpha, is_alphanum},
    range::{ParseError, ParseErrorKind, diagnosis::diagnose},
    subtag::{
        subtag_failure::SubtagFailure,
        subtag_rule::{MAX_SUBTAG_LENGTH, reported_at_start, separator, whole_subtag},
    },
};
use winnow::{
    Parser,
    combinator::{alt, eof, opt, terminated},
    error::ParserError,
};

/// Checks that `text` is a basic language range, `language-range = (1*8ALPHA *("-" 1*8alphanum)) / "*"` (RFC 4647 section 2.1), in any case.
///
/// Every well-formed language tag is a basic range; so are texts such as `de-a` that are not tags.
///
/// ```
/// use endonym_grammar::range::parse_basic_range;
///
/// assert!(parse_basic_range("de-CH-1996").is_ok());
/// assert!(parse_basic_range("*").is_ok());
/// assert!(parse_basic_range("de-*").is_err());
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// # Errors
///
/// A [`ParseError`] naming the first defect of `text` and its byte offset.
pub fn parse_basic_range(text: &str) -> Result<(), ParseError> {
    parse(text, language_range)
}

/// Checks that `text` is an extended language range, `extended-language-range = (1*8ALPHA / "*") *("-" (1*8alphanum / "*"))` (RFC 4647 section 2.2), in any case.
///
/// Every basic range is an extended range.
///
/// ```
/// use endonym_grammar::range::parse_extended_range;
///
/// assert!(parse_extended_range("de-*-DE").is_ok());
/// assert!(parse_extended_range("*-GB").is_ok());
/// assert!(parse_extended_range("de-*x").is_err());
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// # Errors
///
/// A [`ParseError`] naming the first defect of `text` and its byte offset.
pub fn parse_extended_range(text: &str) -> Result<(), ParseError> {
    parse(text, extended_language_range)
}

/// Whether `subtag` is the wildcard `*` of RFC 4647 section 2, which matches any sequence of subtags.
///
/// ```
/// use endonym_grammar::range::is_wildcard;
///
/// assert!(is_wildcard("*"));
/// assert!(!is_wildcard("*x"));
/// # Ok::<(), anyhow::Error>(())
/// ```
#[must_use]
pub fn is_wildcard(subtag: &str) -> bool {
    whole(subtag, wildcard)
}

/// Whether `subtag` is a singleton in the sense of RFC 4647 sections 3.3.2 and 3.4, which is a single letter or digit, `x` included.
///
/// Extended filtering stops at a singleton, and lookup removes one together with the subtag after it. Unlike [`subtag::singleton`](crate::subtag::singleton), which checks the RFC 5646 singleton that starts an extension, this takes `x` and the one-character subtags of private use too.
///
/// ```
/// use endonym_grammar::range::is_singleton;
///
/// assert!(is_singleton("x"));
/// assert!(is_singleton("U"));
/// assert!(!is_singleton("de"));
/// # Ok::<(), anyhow::Error>(())
/// ```
#[must_use]
pub fn is_singleton(subtag: &str) -> bool {
    whole(subtag, singleton)
}

/// Checks all of `text` with `rule`.
fn parse<'i>(text: &'i str, mut rule: impl Parser<Input<'i>, (), SubtagFailure>) -> Result<(), ParseError> {
    if text.is_empty() {
        return Err(ParseError::new(0, ParseErrorKind::Empty));
    }
    rule.parse_next(&mut Input::new(text)).map_err(|failure| diagnose(text, failure))
}

/// Whether `rule` takes all of `text`; the answer is yes or no, so a failure records nothing.
fn whole<'i, O>(text: &'i str, rule: impl Parser<Input<'i>, O, ()>) -> bool {
    terminated(rule, eof).parse_next(&mut Input::new(text)).is_ok()
}

/// `*`, the wildcard character.
const fn is_wildcard_character(character: char) -> bool {
    character == '*'
}

/// `"*"` as a whole subtag.
fn wildcard<'i, E: ParserError<Input<'i>>>(input: &mut Input<'i>) -> Result<&'i str, E> {
    whole_subtag(1, 1, is_wildcard_character).parse_next(input)
}

/// One letter or digit as a whole subtag.
fn singleton<'i, E: ParserError<Input<'i>>>(input: &mut Input<'i>) -> Result<&'i str, E> {
    whole_subtag(1, 1, is_alphanum).parse_next(input)
}

/// `1*8ALPHA`, the first subtag of a range other than `*`.
fn first_subtag<'i>(input: &mut Input<'i>) -> Result<&'i str, SubtagFailure> {
    whole_subtag(1, MAX_SUBTAG_LENGTH, is_alpha).parse_next(input)
}

/// `1*8alphanum`, a later subtag other than `*`.
fn later_subtag<'i>(input: &mut Input<'i>) -> Result<&'i str, SubtagFailure> {
    whole_subtag(1, MAX_SUBTAG_LENGTH, is_alphanum).parse_next(input)
}

/// `*("-" subtag)` through the end of the input. A `-` always starts another subtag, so a subtag that fails after one fails the range where it starts.
fn later_subtags<'i, O>(input: &mut Input<'i>, mut subtag: impl Parser<Input<'i>, O, SubtagFailure>) -> Result<(), SubtagFailure> {
    while opt(separator).parse_next(input)?.is_some() {
        subtag.parse_next(input)?;
    }
    eof.void().parse_next(input)
}

/// `language-range = (1*8ALPHA *("-" 1*8alphanum)) / "*"`, through the end of the input.
///
/// A `*` that is not the whole range fails at its own offset, because the whole-range alternative reports its failure where it started.
fn language_range(input: &mut Input<'_>) -> Result<(), SubtagFailure> {
    alt((reported_at_start(terminated(wildcard, eof)).void(), |input: &mut Input<'_>| {
        first_subtag.parse_next(input)?;
        later_subtags(input, later_subtag)
    }))
    .parse_next(input)
}

/// `extended-language-range = (1*8ALPHA / "*") *("-" (1*8alphanum / "*"))`, through the end of the input.
fn extended_language_range(input: &mut Input<'_>) -> Result<(), SubtagFailure> {
    alt((wildcard, first_subtag)).parse_next(input)?;
    later_subtags(input, alt((wildcard, later_subtag)))
}

#[cfg(test)]
mod tests {
    use crate::range::{ParseError, ParseErrorKind, is_singleton, is_wildcard, parse_basic_range, parse_extended_range};

    #[test]
    fn the_wildcard_is_exactly_one_asterisk() {
        assert!(is_wildcard("*"));
        for text in ["", "**", "*x", "x", "*-*"] {
            assert!(!is_wildcard(text), "{text}");
        }
    }

    #[test]
    fn a_singleton_is_exactly_one_letter_or_digit_x_included() {
        for text in ["a", "X", "x", "7"] {
            assert!(is_singleton(text), "{text}");
        }
        for text in ["", "ab", "*", "-", "a-b", "\u{e9}"] {
            assert!(!is_singleton(text), "{text}");
        }
    }

    #[test]
    fn a_basic_range_is_star_alone_or_letters_then_letters_and_digits() {
        for text in ["*", "de", "DE-ch-1996", "de-a", "x-a", "abcdefgh-12345678"] {
            assert_eq!(parse_basic_range(text), Ok(()), "{text}");
        }
    }

    #[test]
    fn an_extended_range_takes_star_in_every_position() {
        for text in ["*", "*-*", "de-*-DE", "*-GB", "en-*", "de-*-DE-1996", "de"] {
            assert_eq!(parse_extended_range(text), Ok(()), "{text}");
        }
    }

    #[test]
    fn a_star_in_a_basic_range_of_more_than_one_subtag_is_misplaced_where_it_is() {
        assert_eq!(parse_basic_range("*-de"), Err(ParseError::new(0, ParseErrorKind::MisplacedWildcard)));
        assert_eq!(parse_basic_range("de-*"), Err(ParseError::new(3, ParseErrorKind::MisplacedWildcard)));
    }
}
