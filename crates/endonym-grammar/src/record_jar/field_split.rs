//! The fields of a record, read one at a time.

use crate::{
    Input,
    record_jar::{
        FieldBody,
        record_jar_rule::{field, starts_field},
    },
};
use core::iter::FusedIterator;

/// The fields of a record in written order, from [`RecordSpan::fields`](crate::record_jar::RecordSpan::fields) (`field`, RFC 5646 section 3.1.1).
///
/// ```
/// use endonym_grammar::record_jar::parse_record_jar;
///
/// let mut records = parse_record_jar("Type: region\nSubtag: BU\nPreferred-Value: MM\n")?;
/// let record = records
///     .next()
///     .ok_or_else(|| anyhow::anyhow!("the text holds a record"))?;
/// let names: Vec<&str> = record.fields().map(|field| field.name()).collect();
/// assert_eq!(names, ["Type", "Subtag", "Preferred-Value"]);
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone)]
pub struct FieldSplit<'a> {
    /// The lines after the fields read so far; `None` once the end of the record stopped the iterator.
    input: Option<Input<'a>>,
    /// Byte offset of the record in its registry, which the offsets of its fields are counted from.
    base: usize,
}

/// One field of a record as [`FieldSplit`] reads it, with its name and its body (`field = field-name field-sep field-body CRLF`, RFC 5646 section 3.1.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FieldSpan<'a> {
    /// The field name, as written.
    name: &'a str,
    /// Byte offset of the field name in the registry.
    offset: usize,
    /// The text after the `:` and the spaces that follow it, folded lines included.
    body: FieldBody<'a>,
}

impl<'a> FieldSplit<'a> {
    /// The fields of `record`, the lines of a checked record that starts at byte `base` of its registry.
    pub(crate) fn new(record: &'a str, base: usize) -> FieldSplit<'a> {
        FieldSplit {
            input: Some(Input::new(record)),
            base,
        }
    }
}

impl<'a> Iterator for FieldSplit<'a> {
    type Item = FieldSpan<'a>;

    fn next(&mut self) -> Option<FieldSpan<'a>> {
        let input = self.input.as_mut()?;
        let span = starts_field(input).then(|| field(input).ok()).flatten();
        if span.is_none() {
            self.input = None;
        }
        span.map(|span| span.after(self.base))
    }
}

impl FusedIterator for FieldSplit<'_> {}

impl<'a> FieldSpan<'a> {
    /// The field `name` at byte `offset`, with `body`.
    pub(crate) const fn new(name: &'a str, offset: usize, body: FieldBody<'a>) -> FieldSpan<'a> {
        FieldSpan { name, offset, body }
    }

    /// The same field, `base` bytes further on, so its offset counts from the start of the registry instead of its record.
    const fn after(self, base: usize) -> FieldSpan<'a> {
        FieldSpan::new(self.name, self.offset.saturating_add(base), self.body.after(base))
    }

    /// The field name as written, such as `Preferred-Value`.
    #[must_use]
    pub const fn name(&self) -> &'a str {
        self.name
    }

    /// Byte offset of the field name in the registry.
    #[must_use]
    pub const fn offset(&self) -> usize {
        self.offset
    }

    /// The field body as a [`FieldBody`], which is the text after the `:` and the spaces that follow it through the end of its last folded line.
    #[must_use]
    pub const fn body(&self) -> FieldBody<'a> {
        self.body
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use crate::record_jar::{ParseError, parse_record_jar};
    use std::vec::Vec;

    #[test]
    fn fields_report_offsets_in_the_registry() -> Result<(), ParseError> {
        let fields: Vec<(usize, &str, usize, &str)> = parse_record_jar("A: b\n%%\nType: variant\nPrefix:  de\n")?
            .flat_map(|record| record.fields())
            .map(|field| (field.offset(), field.name(), field.body().offset(), field.body().as_str()))
            .collect();
        assert_eq!(fields, [(0, "A", 3, "b"), (8, "Type", 14, "variant"), (22, "Prefix", 31, "de")]);
        Ok(())
    }
}
