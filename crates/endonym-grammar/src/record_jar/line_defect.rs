//! The defect a failure names when the record-jar format stops at the start or at the end of a line.

use crate::{
    Input,
    record_jar::{
        ParseError,
        ParseErrorKind,
        record_jar_rule::{RECORD_SEPARATOR, SPACE},
    },
};
use winnow::stream::Location;

/// The defect of the line at the input, where a field belongs. That line is the first of a record, or one after a record that no separator or end of the text follows.
///
/// Reported at the start of the line, or at the character for one no field holds. The end of the text and a separator line stand where a record needs its first field.
pub(crate) fn line_start_defect(input: &Input<'_>) -> ParseError {
    let offset = input.current_token_start();
    let rest: &str = input;
    let line = first_line(rest);
    let kind = match line.chars().next() {
        None if rest.is_empty() => ParseErrorKind::EmptyRecord,
        None => ParseErrorKind::BlankLine,
        Some(SPACE) if line.trim_start_matches(SPACE).is_empty() => ParseErrorKind::BlankLine,
        Some(SPACE) => ParseErrorKind::MisplacedContinuation,
        Some(character) if character < SPACE => ParseErrorKind::InvalidCharacter(character),
        Some(_) if line == RECORD_SEPARATOR => ParseErrorKind::EmptyRecord,
        Some(_) if line.starts_with(RECORD_SEPARATOR) => ParseErrorKind::MalformedSeparator,
        Some(_) => ParseErrorKind::InvalidFieldName,
    };
    ParseError::new(offset, kind)
}

/// The defect at the input, where a field body stopped and its line end belongs. The defect is a space no folded line follows, a character no field holds, or the end of the text.
pub(crate) fn line_end_defect(input: &Input<'_>) -> ParseError {
    let kind = match input.chars().next() {
        None => ParseErrorKind::MissingLineEnd,
        Some(SPACE) => ParseErrorKind::TrailingSpace,
        Some(character) => ParseErrorKind::InvalidCharacter(character),
    };
    ParseError::new(input.current_token_start(), kind)
}

/// The defect after the `%%` of the separator line that starts at byte `line`, which is the end of the text or more than `%%` on the line.
pub(crate) fn separator_end_defect(input: &Input<'_>, line: usize) -> ParseError {
    if input.is_empty() {
        ParseError::new(input.current_token_start(), ParseErrorKind::MissingLineEnd)
    } else {
        ParseError::new(line, ParseErrorKind::MalformedSeparator)
    }
}

/// The first line of `text`, without its line end.
fn first_line(text: &str) -> &str {
    match text.split_once('\n') {
        Some((line, _)) => line.strip_suffix('\r').unwrap_or(line),
        None => text,
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        Input,
        record_jar::{
            ParseErrorKind,
            line_defect::{first_line, line_end_defect, line_start_defect},
        },
    };

    /// The kind of defect of a line that starts with `text`.
    fn at_line_start(text: &str) -> ParseErrorKind {
        line_start_defect(&Input::new(text)).kind()
    }

    #[test]
    fn the_first_line_ends_before_lf_or_crlf() {
        assert_eq!(first_line("ab\ncd"), "ab");
        assert_eq!(first_line("ab\r\ncd"), "ab");
        assert_eq!(first_line("ab\rcd"), "ab\rcd");
        assert_eq!(first_line("ab"), "ab");
    }

    #[test]
    fn a_line_where_a_field_belongs_is_named_by_how_it_starts() {
        assert_eq!(at_line_start(""), ParseErrorKind::EmptyRecord);
        assert_eq!(at_line_start("%%\nA: b\n"), ParseErrorKind::EmptyRecord);
        assert_eq!(at_line_start("%%"), ParseErrorKind::EmptyRecord);
        assert_eq!(at_line_start("%%%\n"), ParseErrorKind::MalformedSeparator);
        assert_eq!(at_line_start("\n"), ParseErrorKind::BlankLine);
        assert_eq!(at_line_start("\r\n"), ParseErrorKind::BlankLine);
        assert_eq!(at_line_start("   \n"), ParseErrorKind::BlankLine);
        assert_eq!(at_line_start("  more\n"), ParseErrorKind::MisplacedContinuation);
        assert_eq!(at_line_start("\tType: x\n"), ParseErrorKind::InvalidCharacter('\t'));
        assert_eq!(at_line_start("#Type: x\n"), ParseErrorKind::InvalidFieldName);
    }

    #[test]
    fn where_a_line_end_belongs_a_space_a_control_character_or_the_end_is_the_defect() {
        assert_eq!(line_end_defect(&Input::new(" \n")).kind(), ParseErrorKind::TrailingSpace);
        assert_eq!(line_end_defect(&Input::new("\u{0}")).kind(), ParseErrorKind::InvalidCharacter('\u{0}'));
        assert_eq!(line_end_defect(&Input::new("")).kind(), ParseErrorKind::MissingLineEnd);
    }
}
