//! What makes a subtag malformed on its own, whatever position it is in. Every grammar's diagnosis runs this check first.

use crate::{core_rules::is_alphanum, subtag::subtag_rule::MAX_SUBTAG_LENGTH};

/// A subtag that no production of any position takes, whatever it is next to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SubtagDefect {
    /// The subtag has no characters, because the text starts or ends with `-` or holds `--`.
    Empty,
    /// The subtag holds this character, which is not an ASCII letter or digit.
    InvalidCharacter(char),
    /// The subtag has more than eight characters.
    TooLong,
}

/// The subtag of `text` that starts at byte `offset`, up to the next `-` or the end.
///
/// `None` when `offset` is past the end of `text` or not on a character boundary.
pub(crate) fn subtag_at(text: &str, offset: usize) -> Option<&str> {
    text.get(offset..)?.split('-').next()
}

/// The defect of the subtag that starts at byte `offset` of `text`, and the byte offset to report it at. That offset is the character itself for an invalid character, and the start of the subtag otherwise.
///
/// `None` when that subtag is well-formed on its own, when `offset` is past the end of `text` or not on a character boundary, and when `offset` is the end of a text that does not end with `-`. There a required subtag is missing, and the grammar's own cause describes it.
pub(crate) fn subtag_defect(text: &str, offset: usize) -> Option<(usize, SubtagDefect)> {
    let (before, after) = text.split_at_checked(offset)?;
    let subtag = after.split('-').next()?;
    if subtag.is_empty() {
        return (before.is_empty() || before.ends_with('-')).then_some((offset, SubtagDefect::Empty));
    }
    if let Some((index, character)) = subtag.char_indices().find(|&(_, character)| !is_alphanum(character)) {
        return Some((offset + index, SubtagDefect::InvalidCharacter(character)));
    }
    (subtag.len() > MAX_SUBTAG_LENGTH).then_some((offset, SubtagDefect::TooLong))
}

#[cfg(test)]
mod tests {
    use crate::subtag::subtag_defect::{SubtagDefect, subtag_at, subtag_defect};

    #[test]
    fn the_subtag_at_an_offset_runs_to_the_next_dash() {
        assert_eq!(subtag_at("de-CH-1996", 3), Some("CH"));
        assert_eq!(subtag_at("de-CH", 5), Some(""));
        assert_eq!(subtag_at("de", 3), None);
        assert_eq!(subtag_at("ü", 1), None);
    }

    #[test]
    fn an_empty_subtag_after_a_dash_or_at_the_start_is_a_defect() {
        assert_eq!(subtag_defect("en--US", 3), Some((3, SubtagDefect::Empty)));
        assert_eq!(subtag_defect("-en", 0), Some((0, SubtagDefect::Empty)));
        assert_eq!(subtag_defect("en-", 3), Some((3, SubtagDefect::Empty)));
    }

    #[test]
    fn the_end_of_a_text_without_a_trailing_dash_is_no_defect() {
        assert_eq!(subtag_defect("en", 2), None);
    }

    #[test]
    fn an_invalid_character_is_reported_at_its_own_offset() {
        assert_eq!(subtag_defect("en-U$S", 3), Some((4, SubtagDefect::InvalidCharacter('$'))));
        assert_eq!(subtag_defect("de-*x", 3), Some((3, SubtagDefect::InvalidCharacter('*'))));
    }

    #[test]
    fn a_subtag_of_nine_characters_is_too_long_and_one_of_eight_is_not() {
        assert_eq!(subtag_defect("en-abcdefghi", 3), Some((3, SubtagDefect::TooLong)));
        assert_eq!(subtag_defect("en-abcdefgh", 3), None);
    }
}
