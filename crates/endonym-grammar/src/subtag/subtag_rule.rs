//! The whole-subtag primitive and the subtag productions of RFC 5646 section 2.1 built on it.

use crate::{
    Input,
    core_rules::{is_alpha, is_alphanum, is_digit},
    subtag::subtag_failure::SubtagFailure,
};
use winnow::{
    Parser,
    combinator::{alt, eof},
    error::ParserError,
    stream::{Location, Stream},
};

/// The most characters a subtag has in any position, under `1*8alphanum` and its narrower forms.
pub(crate) const MAX_SUBTAG_LENGTH: usize = 8;

/// `x`, the singleton that starts a private use section (RFC 5646 section 2.1 `privateuse`), in the case section 2.1.1 recommends.
pub const PRIVATE_USE_SINGLETON: char = 'x';

/// [`PRIVATE_USE_SINGLETON`] in either case, because ABNF literals are case-insensitive (RFC 5234 section 2.3).
const fn is_private_use_singleton(character: char) -> bool {
    character.eq_ignore_ascii_case(&PRIVATE_USE_SINGLETON)
}

/// `singleton`, an `alphanum` other than `x`, which RFC 5646 section 2.1 reserves for private use.
const fn is_singleton(character: char) -> bool {
    is_alphanum(character) && !is_private_use_singleton(character)
}

/// `parser`, reporting a failure where it started rather than where inside its match it broke off, with the input restored.
pub(crate) fn reported_at_start<'i, O, E>(mut parser: impl Parser<Input<'i>, O, E>) -> impl Parser<Input<'i>, O, E>
where
    E: ParserError<Input<'i>>,
{
    move |input: &mut Input<'i>| {
        let start = input.checkpoint();
        parser.parse_next(input).map_err(|_: E| {
            input.reset(&start);
            E::from_input(input)
        })
    }
}

/// A whole subtag of `min` to `max` characters of `class`.
///
/// The subtag must be followed by `-` or the end of the input, so `alt` and the optional parts of a tag backtrack between readings such as `de-123` (a region) and `de-1234` (a variant). A failure leaves the input untouched and is reported at the start of the subtag, wherever inside it the match broke off, so failures from different productions at one position meet at one offset.
///
/// Every character of a subtag is an ASCII letter or digit (RFC 5646 section 2.1), so the input is read byte by byte, `class` sees only ASCII characters, and a byte outside ASCII ends the subtag.
pub(crate) fn whole_subtag<'i, E>(min: usize, max: usize, class: fn(char) -> bool) -> impl Parser<Input<'i>, &'i str, E>
where
    E: ParserError<Input<'i>>,
{
    move |input: &mut Input<'i>| {
        let bytes = input.as_bytes();
        let length = bytes
            .iter()
            .take(max + 1)
            .take_while(|&&byte| byte.is_ascii() && class(char::from(byte)))
            .count();
        let separated = matches!(bytes.get(length), None | Some(b'-'));
        if separated && (min..=max).contains(&length) {
            Ok(input.next_slice(length))
        } else {
            Err(E::from_input(input))
        }
    }
}

/// `"-"`, the separator before every subtag after the first, in tags, ranges and extensions alike.
pub(crate) fn separator<'i, E>(input: &mut Input<'i>) -> Result<(), E>
where
    E: ParserError<Input<'i>>,
{
    if input.starts_with('-') {
        input.next_slice(1);
        Ok(())
    } else {
        Err(E::from_input(input))
    }
}

/// `2*3ALPHA`, the shortest ISO 639 code and the only form of primary language that extended language subtags may follow.
pub(crate) fn shortest_language<'i, E: ParserError<Input<'i>>>(input: &mut Input<'i>) -> Result<&'i str, E> {
    whole_subtag(2, 3, is_alpha).parse_next(input)
}

/// `4ALPHA / 5*8ALPHA`, a primary language subtag reserved for future use or registered on its own.
pub(crate) fn longer_language<'i, E: ParserError<Input<'i>>>(input: &mut Input<'i>) -> Result<&'i str, E> {
    whole_subtag(4, MAX_SUBTAG_LENGTH, is_alpha).parse_next(input)
}

/// A primary language subtag of any length, without extended language subtags.
pub(crate) fn language<'i, E: ParserError<Input<'i>>>(input: &mut Input<'i>) -> Result<&'i str, E> {
    alt((shortest_language, longer_language)).parse_next(input)
}

/// One `3ALPHA` extended language subtag; the `language` production counts how many follow a primary language.
pub(crate) fn extlang<'i, E: ParserError<Input<'i>>>(input: &mut Input<'i>) -> Result<&'i str, E> {
    whole_subtag(3, 3, is_alpha).parse_next(input)
}

/// `script = 4ALPHA`.
pub(crate) fn script<'i, E: ParserError<Input<'i>>>(input: &mut Input<'i>) -> Result<&'i str, E> {
    whole_subtag(4, 4, is_alpha).parse_next(input)
}

/// `region = 2ALPHA / 3DIGIT`.
pub(crate) fn region<'i, E: ParserError<Input<'i>>>(input: &mut Input<'i>) -> Result<&'i str, E> {
    alt((whole_subtag(2, 2, is_alpha), whole_subtag(3, 3, is_digit))).parse_next(input)
}

/// `variant = 5*8alphanum / (DIGIT 3alphanum)`, read in one pass as four to eight `alphanum` with the first a digit when there are four.
pub(crate) fn variant<'i, E: ParserError<Input<'i>>>(input: &mut Input<'i>) -> Result<&'i str, E> {
    whole_subtag(4, MAX_SUBTAG_LENGTH, is_alphanum)
        .verify(|text: &str| text.len() > 4 || text.starts_with(is_digit))
        .parse_next(input)
}

/// `singleton`, the subtag that starts an extension, as its character.
pub(crate) fn singleton<'i, E: ParserError<Input<'i>>>(input: &mut Input<'i>) -> Result<char, E> {
    whole_subtag(1, 1, is_singleton).verify_map(|text: &str| text.chars().next()).parse_next(input)
}

/// One `2*8alphanum` subtag of an extension.
pub(crate) fn extension_subtag<'i, E: ParserError<Input<'i>>>(input: &mut Input<'i>) -> Result<&'i str, E> {
    whole_subtag(2, MAX_SUBTAG_LENGTH, is_alphanum).parse_next(input)
}

/// `x`, the singleton that starts private use.
pub(crate) fn private_use_singleton<'i, E: ParserError<Input<'i>>>(input: &mut Input<'i>) -> Result<&'i str, E> {
    whole_subtag(1, 1, is_private_use_singleton).parse_next(input)
}

/// One `1*8alphanum` subtag of private use.
pub(crate) fn private_use_subtag<'i, E: ParserError<Input<'i>>>(input: &mut Input<'i>) -> Result<&'i str, E> {
    whole_subtag(1, MAX_SUBTAG_LENGTH, is_alphanum).parse_next(input)
}

/// The end of the input, for the grammars that read their defect from the subtag where they stop.
///
/// A whole subtag is always followed by `-` or the end, so input left here starts with `-`, and the failure is reported at the subtag after it.
pub(crate) fn end_of_subtags(input: &mut Input<'_>) -> Result<(), SubtagFailure> {
    eof.void().parse_next(input).map_err(|_: SubtagFailure| {
        let offset = input.current_token_start();
        SubtagFailure::new(if input.starts_with('-') { offset + 1 } else { offset })
    })
}

#[cfg(test)]
mod tests {
    use crate::{
        Input,
        subtag::{
            subtag_failure::SubtagFailure,
            subtag_rule::{end_of_subtags, extlang, language, region, singleton, variant, whole_subtag},
        },
    };
    use winnow::Parser;

    /// The failure of a subtag rule at byte `offset` of its input.
    const fn failure_at(offset: usize) -> SubtagFailure {
        SubtagFailure::new(offset)
    }

    #[test]
    fn whole_subtag_takes_a_subtag_followed_by_a_dash_and_stops_before_the_dash() {
        let mut input = Input::new("abc-def");
        let taken: Result<&str, SubtagFailure> = whole_subtag(1, 8, char::is_alphanumeric).parse_next(&mut input);
        assert_eq!(taken, Ok("abc"));
        assert_eq!(*input, "-def");
    }

    #[test]
    fn whole_subtag_refuses_a_prefix_of_a_longer_subtag_and_reports_the_subtag_start() {
        let mut input = Input::new("abcd");
        let taken: Result<&str, SubtagFailure> = whole_subtag(2, 3, char::is_alphabetic).parse_next(&mut input);
        assert_eq!(taken, Err(failure_at(0)));
        assert_eq!(*input, "abcd");
    }

    #[test]
    fn language_accepts_two_to_eight_letters() {
        for text in ["en", "deu", "root", "abcdefgh"] {
            assert_eq!(language::<SubtagFailure>.parse_next(&mut Input::new(text)), Ok(text), "{text}");
        }
    }

    #[test]
    fn language_refuses_one_letter_nine_letters_and_digits_at_the_subtag_start() {
        for text in ["a", "abcdefghi", "e1", "123"] {
            assert_eq!(language.parse_next(&mut Input::new(text)), Err(failure_at(0)), "{text}");
        }
    }

    #[test]
    fn extlang_is_exactly_three_letters() {
        assert_eq!(extlang::<SubtagFailure>.parse_next(&mut Input::new("cmn")), Ok("cmn"));
        assert_eq!(extlang.parse_next(&mut Input::new("cmnn")), Err(failure_at(0)));
    }

    #[test]
    fn region_is_two_letters_or_three_digits() {
        assert_eq!(region::<SubtagFailure>.parse_next(&mut Input::new("DE")), Ok("DE"));
        assert_eq!(region::<SubtagFailure>.parse_next(&mut Input::new("419")), Ok("419"));
        for text in ["D1", "41", "DEU", "4190"] {
            assert_eq!(region.parse_next(&mut Input::new(text)), Err(failure_at(0)), "{text}");
        }
    }

    #[test]
    fn variant_is_five_to_eight_alphanumerics_or_a_digit_and_three_alphanumerics() {
        for text in ["rozaj", "1996", "1abc", "abcdefgh"] {
            assert_eq!(variant::<SubtagFailure>.parse_next(&mut Input::new(text)), Ok(text), "{text}");
        }
        for text in ["abcd", "123", "abcdefghi"] {
            assert_eq!(variant.parse_next(&mut Input::new(text)), Err(failure_at(0)), "{text}");
        }
    }

    #[test]
    fn singleton_is_one_alphanumeric_other_than_x() {
        assert_eq!(singleton::<SubtagFailure>.parse_next(&mut Input::new("a")), Ok('a'));
        assert_eq!(singleton::<SubtagFailure>.parse_next(&mut Input::new("7")), Ok('7'));
        for text in ["x", "X", "ab"] {
            assert_eq!(singleton.parse_next(&mut Input::new(text)), Err(failure_at(0)), "{text}");
        }
    }

    #[test]
    fn input_left_after_a_subtag_fails_the_end_at_the_subtag_after_the_dash() {
        let mut input = Input::new("ca-gregory");
        let key: Result<&str, SubtagFailure> = whole_subtag(2, 2, char::is_alphabetic).parse_next(&mut input);
        assert_eq!(key, Ok("ca"));
        assert_eq!(end_of_subtags(&mut input), Err(SubtagFailure::new(3)));
        assert_eq!(end_of_subtags(&mut Input::new("")), Ok(()));
    }
}
