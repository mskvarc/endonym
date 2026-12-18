//! Validators that accept a text only when it is exactly one subtag of a given kind.

use crate::{
    Input,
    subtag::subtag_rule,
    tag::{
        Expected,
        ParseError,
        ParseErrorKind,
        diagnosis::diagnose,
        failure::{Failure, Farthest},
        language_tag_rule::end,
    },
};
use winnow::Parser;

/// Checks that `text` is one primary language subtag, `2*3ALPHA / 4ALPHA / 5*8ALPHA` (RFC 5646 sections 2.1 and 2.2.1), in any case.
///
/// ```
/// use endonym_grammar::subtag;
///
/// assert!(subtag::language("zh").is_ok());
/// assert!(subtag::language("zh-cmn").is_err());
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// # Errors
///
/// A [`ParseError`] naming the first defect of `text` and its byte offset.
pub fn language(text: &str) -> Result<(), ParseError> {
    exactly(text, subtag_rule::language.context(Expected::Language))
}

/// Checks that `text` is one extended language subtag, `3ALPHA` (RFC 5646 sections 2.1 and 2.2.2).
///
/// ```
/// use endonym_grammar::subtag;
///
/// assert!(subtag::extlang("cmn").is_ok());
/// assert!(subtag::extlang("cm").is_err());
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// # Errors
///
/// A [`ParseError`] naming the first defect of `text` and its byte offset.
pub fn extlang(text: &str) -> Result<(), ParseError> {
    exactly(text, subtag_rule::extlang.context(Expected::Extlang))
}

/// Checks that `text` is one script subtag, `4ALPHA` (RFC 5646 sections 2.1 and 2.2.3).
///
/// ```
/// use endonym_grammar::subtag;
///
/// assert!(subtag::script("Latn").is_ok());
/// assert!(subtag::script("Lat").is_err());
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// # Errors
///
/// A [`ParseError`] naming the first defect of `text` and its byte offset.
pub fn script(text: &str) -> Result<(), ParseError> {
    exactly(text, subtag_rule::script.context(Expected::Script))
}

/// Checks that `text` is one region subtag, `2ALPHA / 3DIGIT` (RFC 5646 sections 2.1 and 2.2.4).
///
/// ```
/// use endonym_grammar::subtag;
///
/// assert!(subtag::region("DE").is_ok());
/// assert!(subtag::region("419").is_ok());
/// assert!(subtag::region("DEU").is_err());
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// # Errors
///
/// A [`ParseError`] naming the first defect of `text` and its byte offset.
pub fn region(text: &str) -> Result<(), ParseError> {
    exactly(text, subtag_rule::region.context(Expected::Region))
}

/// Checks that `text` is one variant subtag, `5*8alphanum / (DIGIT 3alphanum)` (RFC 5646 sections 2.1 and 2.2.5).
///
/// ```
/// use endonym_grammar::subtag;
///
/// assert!(subtag::variant("rozaj").is_ok());
/// assert!(subtag::variant("1996").is_ok());
/// assert!(subtag::variant("abcd").is_err());
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// # Errors
///
/// A [`ParseError`] naming the first defect of `text` and its byte offset.
pub fn variant(text: &str) -> Result<(), ParseError> {
    exactly(text, subtag_rule::variant.context(Expected::Variant))
}

/// Checks that `text` is one extension singleton, an `alphanum` other than `x` (RFC 5646 sections 2.1 and 2.2.6).
///
/// ```
/// use endonym_grammar::subtag;
///
/// assert!(subtag::singleton("u").is_ok());
/// assert!(subtag::singleton("x").is_err());
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// # Errors
///
/// A [`ParseError`] naming the first defect of `text` and its byte offset.
pub fn singleton(text: &str) -> Result<(), ParseError> {
    exactly(text, subtag_rule::singleton.context(Expected::Singleton))
}

/// Checks that `text` is one extension subtag, `2*8alphanum` (RFC 5646 sections 2.1 and 2.2.6).
///
/// ```
/// use endonym_grammar::subtag;
///
/// assert!(subtag::extension_subtag("gregory").is_ok());
/// assert!(subtag::extension_subtag("g").is_err());
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// # Errors
///
/// A [`ParseError`] naming the first defect of `text` and its byte offset.
pub fn extension_subtag(text: &str) -> Result<(), ParseError> {
    exactly(text, subtag_rule::extension_subtag.context(Expected::ExtensionSubtag))
}

/// Checks that `text` is one private use subtag, `1*8alphanum` (RFC 5646 sections 2.1 and 2.2.7).
///
/// ```
/// use endonym_grammar::subtag;
///
/// assert!(subtag::private_use_subtag("phonebk").is_ok());
/// assert!(subtag::private_use_subtag("phone_bk").is_err());
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// # Errors
///
/// A [`ParseError`] naming the first defect of `text` and its byte offset.
pub fn private_use_subtag(text: &str) -> Result<(), ParseError> {
    exactly(text, subtag_rule::private_use_subtag.context(Expected::PrivateUseSubtag))
}

/// Accepts `text` when `rule` takes all of it as one subtag.
fn exactly<'i, O>(text: &'i str, mut rule: impl Parser<Input<'i>, O, Failure>) -> Result<(), ParseError> {
    if text.is_empty() {
        return Err(ParseError::new(0, ParseErrorKind::Empty));
    }
    let mut input = Input::new(text);
    rule.parse_next(&mut input)
        .and_then(|_| end(&mut input, Farthest::new()))
        .map_err(|failure| diagnose(text, failure))
}

#[cfg(test)]
mod tests {
    use crate::{
        subtag::{extension_subtag, extlang, language, private_use_subtag, region, script, singleton, variant},
        tag::{Expected, ExpectedSet, ParseError, ParseErrorKind},
    };

    /// The error of a subtag at byte `offset` where only `expected` may stand.
    fn misplaced(offset: usize, expected: Expected) -> ParseError {
        ParseError::new(
            offset,
            ParseErrorKind::Misplaced {
                expected: ExpectedSet::only(expected),
            },
        )
    }

    #[test]
    fn validators_accept_one_subtag_of_their_kind_in_any_case() {
        assert_eq!(language("ZH"), Ok(()));
        assert_eq!(extlang("CMN"), Ok(()));
        assert_eq!(script("latn"), Ok(()));
        assert_eq!(region("de"), Ok(()));
        assert_eq!(variant("ROZAJ"), Ok(()));
        assert_eq!(singleton("U"), Ok(()));
        assert_eq!(extension_subtag("Gregory"), Ok(()));
        assert_eq!(private_use_subtag("A"), Ok(()));
    }

    #[test]
    fn validators_refuse_an_empty_text() {
        assert_eq!(language("").map_err(|error| error.kind()), Err(ParseErrorKind::Empty));
    }

    #[test]
    fn a_subtag_of_another_shape_is_reported_as_misplaced_at_its_start() {
        assert_eq!(language("e"), Err(misplaced(0, Expected::Language)));
        assert_eq!(extlang("cmnn"), Err(misplaced(0, Expected::Extlang)));
        assert_eq!(script("Lat"), Err(misplaced(0, Expected::Script)));
        assert_eq!(region("DEU"), Err(misplaced(0, Expected::Region)));
        assert_eq!(variant("abcd"), Err(misplaced(0, Expected::Variant)));
        assert_eq!(singleton("x"), Err(misplaced(0, Expected::Singleton)));
        assert_eq!(extension_subtag("g"), Err(misplaced(0, Expected::ExtensionSubtag)));
    }

    #[test]
    fn a_private_use_subtag_is_refused_at_its_defect() {
        assert_eq!(private_use_subtag("phone_bk"), Err(ParseError::new(5, ParseErrorKind::InvalidCharacter('_'))));
        assert_eq!(private_use_subtag("abcdefghi"), Err(ParseError::new(0, ParseErrorKind::SubtagTooLong)));
    }

    #[test]
    fn text_after_the_subtag_is_reported_where_the_end_was_expected() {
        assert_eq!(language("zh-cmn"), Err(misplaced(3, Expected::End)));
    }

    #[test]
    fn malformed_text_is_reported_by_its_defect() {
        assert_eq!(region("D_"), Err(ParseError::new(1, ParseErrorKind::InvalidCharacter('_'))));
        assert_eq!(variant("abcdefghi"), Err(ParseError::new(0, ParseErrorKind::SubtagTooLong)));
        assert_eq!(language("-en"), Err(ParseError::new(0, ParseErrorKind::EmptySubtag)));
        assert_eq!(language("en-"), Err(ParseError::new(3, ParseErrorKind::EmptySubtag)));
    }
}
