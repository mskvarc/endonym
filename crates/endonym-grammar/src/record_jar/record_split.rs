//! The records of a registry, read one at a time.

use crate::{
    Input,
    record_jar::{
        FieldSplit,
        record_jar_rule::{record, separator},
    },
};
use core::iter::FusedIterator;

/// The records of a text [`parse_record_jar`](crate::record_jar::parse_record_jar) accepted, in written order (`registry`, RFC 5646 section 3.1.1).
///
/// ```
/// use endonym_grammar::record_jar::parse_record_jar;
///
/// let records = parse_record_jar("File-Date: 2026-11-30\n%%\nType: script\nSubtag: Latn\n")?;
/// let offsets: Vec<usize> = records.map(|record| record.offset()).collect();
/// assert_eq!(offsets, [0, 25]);
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone)]
pub struct RecordSplit<'a> {
    /// The text after the records read so far; `None` once the end of the text stopped the iterator.
    input: Option<Input<'a>>,
}

/// One record of a registry as [`RecordSplit`] reads it, with its fields, each on its own line, and where it starts (`record`, RFC 5646 section 3.1.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RecordSpan<'a> {
    /// The lines of the record's fields, each with its line end; the separator after it is no part of it.
    text: &'a str,
    /// Byte offset of the record in the registry.
    offset: usize,
}

impl<'a> RecordSplit<'a> {
    /// The records of `text`, which [`parse_record_jar`](crate::record_jar::parse_record_jar) has checked.
    pub(crate) fn new(text: &'a str) -> RecordSplit<'a> {
        RecordSplit { input: Some(Input::new(text)) }
    }
}

impl<'a> Iterator for RecordSplit<'a> {
    type Item = RecordSpan<'a>;

    fn next(&mut self) -> Option<RecordSpan<'a>> {
        let input = self.input.as_mut()?;
        let span = record(input).ok();
        let separated = span.is_some() && !input.is_empty() && separator(input).is_ok();
        if !separated {
            self.input = None;
        }
        span
    }
}

impl FusedIterator for RecordSplit<'_> {}

impl<'a> RecordSpan<'a> {
    /// The record `text`, its fields' lines, which starts at byte `offset` of its registry.
    pub(crate) const fn new(text: &'a str, offset: usize) -> RecordSpan<'a> {
        RecordSpan { text, offset }
    }

    /// The lines of the record's fields as written, each with its line end.
    #[must_use]
    pub const fn as_str(&self) -> &'a str {
        self.text
    }

    /// Byte offset of the record, its first field name, in the registry.
    #[must_use]
    pub const fn offset(&self) -> usize {
        self.offset
    }

    /// The fields of the record, in written order.
    #[must_use]
    pub fn fields(&self) -> FieldSplit<'a> {
        FieldSplit::new(self.text, self.offset)
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use crate::record_jar::{ParseError, RecordSpan, parse_record_jar};
    use std::vec::Vec;

    #[test]
    fn each_record_is_read_with_its_offset_and_without_the_separator() -> Result<(), ParseError> {
        let records: Vec<RecordSpan<'_>> = parse_record_jar("A: b\n%%\nC: d\nE: f\n%%\nG: h\n")?.collect();
        assert_eq!(
            records.iter().map(|record| (record.offset(), record.as_str())).collect::<Vec<_>>(),
            [(0, "A: b\n"), (8, "C: d\nE: f\n"), (21, "G: h\n")]
        );
        Ok(())
    }

    #[test]
    fn the_records_end_and_stay_ended() -> Result<(), ParseError> {
        let mut records = parse_record_jar("A: b\n")?;
        assert!(records.next().is_some());
        assert_eq!(records.next(), None);
        assert_eq!(records.next(), None);
        Ok(())
    }
}
