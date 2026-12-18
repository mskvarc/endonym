//! The productions of the record-jar format of RFC 5646 section 3.1.1 (Figure 3) that a registry is read with, and the entry point that checks a whole text with them.

use crate::{
    Input,
    core_rules::is_alphanum,
    record_jar::{
        FieldBody,
        FieldSpan,
        ParseError,
        ParseErrorKind,
        RecordSpan,
        RecordSplit,
        line_defect::{line_end_defect, line_start_defect, separator_end_defect},
    },
};
use winnow::{
    Parser,
    combinator::{alt, opt, repeat},
    error::EmptyError,
    stream::Location,
    token::{literal, take_while},
};

/// The line between two records, without its line end.
pub(crate) const RECORD_SEPARATOR: &str = "%%";

/// `SP`, which separates the words of a field body, surrounds `:` and indents a folded line.
pub(crate) const SPACE: char = ' ';

/// `CHARS = %x21-10FFFF`, a character of a field body other than a space.
const fn is_body_character(character: char) -> bool {
    character > SPACE
}

/// `ALPHA / DIGIT / "-"`, a character of a field name.
const fn is_name_character(character: char) -> bool {
    is_alphanum(character) || character == '-'
}

/// Checks that `text` is in the record-jar format of RFC 5646 section 3.1.1 and returns its records.
///
/// `registry = record *("%%" CRLF record)`, where a record is one or more fields, each a name, `:` and a body on one line, and a body may continue on lines that start with a space (folding). A line ends with `CRLF`, as the ABNF writes it, or with `LF` alone, as the registry file IANA publishes does. Any character from U+0021 on stands in a body, so descriptions in any script are read as written.
///
/// ```
/// use endonym_grammar::record_jar::parse_record_jar;
///
/// let text = "File-Date: 2026-11-30\n%%\nType: language\nSubtag: ia\nDescription: Interlingua (International Auxiliary Language\n  Association)\n";
/// let mut records = parse_record_jar(text)?;
/// assert!(records.next().is_some());
/// let description = records
///     .next()
///     .and_then(|record| record.fields().find(|field| field.name() == "Description"));
/// assert_eq!(
///     description.map(|field| field.body().to_string()),
///     Some(String::from("Interlingua (International Auxiliary Language Association)"))
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// # Errors
///
/// A [`ParseError`] naming the first defect of `text` and its byte offset.
pub fn parse_record_jar(text: &str) -> Result<RecordSplit<'_>, ParseError> {
    if text.is_empty() {
        return Err(ParseError::new(0, ParseErrorKind::Empty));
    }
    let mut input = Input::new(text);
    record(&mut input)?;
    while !input.is_empty() {
        separator(&mut input)?;
        record(&mut input)?;
    }
    Ok(RecordSplit::new(text))
}

/// `record = 1*field`, read from the start of a line up to a line that starts no field.
pub(crate) fn record<'i>(input: &mut Input<'i>) -> Result<RecordSpan<'i>, ParseError> {
    let offset = input.current_token_start();
    fields.take().parse_next(input).map(|text| RecordSpan::new(text, offset))
}

/// `1*field`, read as the first field, which a record needs, and then every field that starts a line.
fn fields(input: &mut Input<'_>) -> Result<(), ParseError> {
    field(input)?;
    while starts_field(input) {
        field(input)?;
    }
    Ok(())
}

/// Whether a field starts at the input. A field name starts with a letter or a digit, and no other line does.
pub(crate) fn starts_field(input: &Input<'_>) -> bool {
    input.starts_with(is_alphanum)
}

/// `field = field-name field-sep field-body CRLF`, read from the start of a line.
///
/// Once a field name is read, the line is a field, so a defect after it is reported where it is.
pub(crate) fn field<'i>(input: &mut Input<'i>) -> Result<FieldSpan<'i>, ParseError> {
    let offset = input.current_token_start();
    let name = field_name.parse_next(input).map_err(|_: EmptyError| line_start_defect(input))?;
    field_separator
        .parse_next(input)
        .map_err(|_: EmptyError| ParseError::new(input.current_token_start(), ParseErrorKind::MissingFieldSeparator))?;
    let body_offset = input.current_token_start();
    let body = field_body.parse_next(input).map_err(|_: EmptyError| line_end_defect(input))?;
    line_end.parse_next(input).map_err(|_: EmptyError| line_end_defect(input))?;
    Ok(FieldSpan::new(name, offset, FieldBody::new(body, body_offset)))
}

/// `field-name = (ALPHA / DIGIT) [*(ALPHA / DIGIT / "-") (ALPHA / DIGIT)]`.
fn field_name<'i>(input: &mut Input<'i>) -> Result<&'i str, EmptyError> {
    take_while(1.., is_name_character)
        .verify(|name: &str| name.starts_with(is_alphanum) && name.ends_with(is_alphanum))
        .parse_next(input)
}

/// `field-sep = *SP ":" *SP`; a failure leaves the input where the `:` belongs.
fn field_separator(input: &mut Input<'_>) -> Result<(), EmptyError> {
    (take_while(0.., SPACE), ':', take_while(0.., SPACE)).void().parse_next(input)
}

/// `field-body = *([[*SP CRLF] 1*SP] 1*CHARS)`, the longest body at the input with its folds.
///
/// A body is words of `CHARS`, each after the spaces or the fold that separates it from the word before; spaces with no word after them belong to no body.
fn field_body<'i>(input: &mut Input<'i>) -> Result<&'i str, EmptyError> {
    repeat::<_, _, (), _, _>(0.., (opt(gap), take_while(1.., is_body_character)))
        .take()
        .parse_next(input)
}

/// `[*SP CRLF] 1*SP`, the spaces between two words of a body on one line, or a fold, which is the line end with the spaces around it.
fn gap(input: &mut Input<'_>) -> Result<(), EmptyError> {
    (opt((take_while(0.., SPACE), line_end)), take_while(1.., SPACE)).void().parse_next(input)
}

/// `CRLF`, as the ABNF writes a line end, or `LF` alone, as the registry file is written.
fn line_end<'i>(input: &mut Input<'i>) -> Result<&'i str, EmptyError> {
    alt(("\n", "\r\n")).parse_next(input)
}

/// `"%%" CRLF`, the line between two records.
pub(crate) fn separator(input: &mut Input<'_>) -> Result<(), ParseError> {
    let line = input.current_token_start();
    literal(RECORD_SEPARATOR).parse_next(input).map_err(|_: EmptyError| line_start_defect(input))?;
    line_end.void().parse_next(input).map_err(|_: EmptyError| separator_end_defect(input, line))
}

#[cfg(test)]
mod tests {
    extern crate std;

    use crate::record_jar::{ParseError, ParseErrorKind, parse_record_jar};
    use std::vec::Vec;

    /// The records of a registry, each its fields' names and bodies.
    type Records<'a> = Vec<Vec<(&'a str, &'a str)>>;

    /// The records of `text`, or the byte offset and kind of the error that refuses it.
    fn records(text: &str) -> Result<Records<'_>, (usize, ParseErrorKind)> {
        parse_record_jar(text)
            .map(|records| {
                records
                    .map(|record| record.fields().map(|field| (field.name(), field.body().as_str())).collect())
                    .collect()
            })
            .map_err(|error: ParseError| (error.offset(), error.kind()))
    }

    #[test]
    fn records_are_fields_up_to_a_separator_line() {
        assert_eq!(
            records("File-Date: 2026-11-30\n%%\nType: language\nSubtag: de\n"),
            Ok(Vec::from([
                Vec::from([("File-Date", "2026-11-30")]),
                Vec::from([("Type", "language"), ("Subtag", "de")])
            ]))
        );
    }

    #[test]
    fn a_line_ends_with_crlf_or_lf() {
        assert_eq!(
            records("A: b\r\n%%\r\nC: d\n"),
            Ok(Vec::from([Vec::from([("A", "b")]), Vec::from([("C", "d")])]))
        );
    }

    #[test]
    fn spaces_around_the_colon_are_no_part_of_the_name_or_the_body() {
        assert_eq!(records("Name  :  two words\n"), Ok(Vec::from([Vec::from([("Name", "two words")])])));
        assert_eq!(records("Comments:\n"), Ok(Vec::from([Vec::from([("Comments", "")])])));
        assert_eq!(records("Comments:   \n"), Ok(Vec::from([Vec::from([("Comments", "")])])));
    }

    #[test]
    fn a_line_that_starts_with_a_space_continues_the_body_before_it() {
        assert_eq!(
            records("Description: one\n  two \n three\nAdded: 2005-10-16\n"),
            Ok(Vec::from([Vec::from([("Description", "one\n  two \n three"), ("Added", "2005-10-16")])]))
        );
        assert_eq!(records("Description:\n  one\n"), Ok(Vec::from([Vec::from([("Description", "\n  one")])])));
    }

    #[test]
    fn a_field_name_starts_and_ends_with_a_letter_or_a_digit() {
        assert_eq!(records("Suppress-Script: Latn\n").map(|records| records.len()), Ok(1));
        assert_eq!(records("Type-: language\n"), Err((0, ParseErrorKind::InvalidFieldName)));
        assert_eq!(records("A: b\n-B: c\n"), Err((5, ParseErrorKind::InvalidFieldName)));
    }

    #[test]
    fn each_defect_is_reported_where_it_is() {
        assert_eq!(records(""), Err((0, ParseErrorKind::Empty)));
        assert_eq!(records("Type language\n"), Err((5, ParseErrorKind::MissingFieldSeparator)));
        assert_eq!(records("Type: language \n"), Err((14, ParseErrorKind::TrailingSpace)));
        assert_eq!(records("Type: lang\tuage\n"), Err((10, ParseErrorKind::InvalidCharacter('\t'))));
        assert_eq!(records("Type: language"), Err((14, ParseErrorKind::MissingLineEnd)));
        assert_eq!(records("A: b\n\nC: d\n"), Err((5, ParseErrorKind::BlankLine)));
        assert_eq!(records("A: b\n  \nC: d\n"), Err((5, ParseErrorKind::BlankLine)));
        assert_eq!(records("A: b\n%%\n  c\n"), Err((8, ParseErrorKind::MisplacedContinuation)));
        assert_eq!(records("%%\nA: b\n"), Err((0, ParseErrorKind::EmptyRecord)));
        assert_eq!(records("A: b\n%%\n%%\nC: d\n"), Err((8, ParseErrorKind::EmptyRecord)));
        assert_eq!(records("A: b\n%%\n"), Err((8, ParseErrorKind::EmptyRecord)));
        assert_eq!(records("A: b\n%%"), Err((7, ParseErrorKind::MissingLineEnd)));
        assert_eq!(records("A: b\n%% \nC: d\n"), Err((5, ParseErrorKind::MalformedSeparator)));
        assert_eq!(records("A: b\n%x\n"), Err((5, ParseErrorKind::InvalidFieldName)));
        assert_eq!(records("A: b\r\r\n"), Err((4, ParseErrorKind::InvalidCharacter('\r'))));
        assert_eq!(records("\u{feff}A: b\n"), Err((0, ParseErrorKind::InvalidFieldName)));
    }
}
