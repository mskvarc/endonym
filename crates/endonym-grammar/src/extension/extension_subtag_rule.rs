//! The single-subtag productions of the `-u-` and `-t-` extensions, built on the whole-subtag primitive.

use crate::{
    Input,
    core_rules::{is_alpha, is_alphanum, is_digit},
    subtag::{
        subtag_failure::SubtagFailure,
        subtag_rule::{MAX_SUBTAG_LENGTH, whole_subtag},
    },
};
use winnow::Parser;

/// `alphanum{3,8}`, an attribute or a type subtag of the `-u-` extension (`uattribute` and the subtags of `uvalue`, Unicode Technical Standard #35 section 3.2), or a subtag of a `-t-` field (`3*8alphanum`, RFC 6497 section 2.2).
pub(crate) fn value_subtag<'i>(input: &mut Input<'i>) -> Result<&'i str, SubtagFailure> {
    whole_subtag(3, MAX_SUBTAG_LENGTH, is_alphanum).parse_next(input)
}

/// `ukey = alphanum alpha` (Unicode Technical Standard #35 section 3.2), the key that starts a `-u-` keyword.
///
/// RFC 6067 section 2.1 lets a key be any two characters; UTS #35 takes a letter as the second, so no key has the shape of a `-t-` field separator.
pub(crate) fn key_subtag<'i>(input: &mut Input<'i>) -> Result<&'i str, SubtagFailure> {
    whole_subtag(2, 2, is_alphanum).verify(|text: &str| text.ends_with(is_alpha)).parse_next(input)
}

/// `fsep = ALPHA DIGIT` (RFC 6497 section 2.2), the separator that starts a `-t-` field.
pub(crate) fn field_separator_subtag<'i>(input: &mut Input<'i>) -> Result<&'i str, SubtagFailure> {
    whole_subtag(2, 2, is_alphanum)
        .verify(|text: &str| text.starts_with(is_alpha) && text.ends_with(is_digit))
        .parse_next(input)
}

#[cfg(test)]
mod tests {
    use crate::{
        Input,
        extension::extension_subtag_rule::{field_separator_subtag, key_subtag, value_subtag},
        subtag::subtag_failure::SubtagFailure,
    };
    use winnow::Parser;

    #[test]
    fn a_value_subtag_has_three_to_eight_letters_and_digits() {
        for text in ["abc", "phonebk", "2007", "v21a", "12345678"] {
            assert_eq!(value_subtag.parse_next(&mut Input::new(text)), Ok(text), "{text}");
        }
        for text in ["ab", "abcdefghi"] {
            assert_eq!(value_subtag.parse_next(&mut Input::new(text)), Err(SubtagFailure::new(0)), "{text}");
        }
    }

    #[test]
    fn a_key_is_a_letter_or_digit_then_a_letter() {
        for text in ["ca", "CO", "5a", "kA"] {
            assert_eq!(key_subtag.parse_next(&mut Input::new(text)), Ok(text), "{text}");
        }
        for text in ["c1", "12", "c", "cal"] {
            assert_eq!(key_subtag.parse_next(&mut Input::new(text)), Err(SubtagFailure::new(0)), "{text}");
        }
    }

    #[test]
    fn a_field_separator_is_a_letter_then_a_digit() {
        for text in ["m0", "H0", "x9"] {
            assert_eq!(field_separator_subtag.parse_next(&mut Input::new(text)), Ok(text), "{text}");
        }
        for text in ["0m", "mm", "00", "m", "m00"] {
            assert_eq!(field_separator_subtag.parse_next(&mut Input::new(text)), Err(SubtagFailure::new(0)), "{text}");
        }
    }

    #[test]
    fn a_failed_subtag_leaves_the_input_where_it_was() {
        let mut input = Input::new("c1-abc");
        assert_eq!(key_subtag.parse_next(&mut input), Err(SubtagFailure::new(0)));
        assert_eq!(*input, "c1-abc");
    }
}
