//! The fields of a `-t-` extension, read one at a time.

use crate::{
    Input,
    extension::extension_subtag_rule::{field_separator_subtag, value_subtag},
    subtag::{subtag_failure::SubtagFailure, subtag_rule::separator},
};
use core::iter::FusedIterator;
use winnow::{
    Parser,
    combinator::{preceded, repeat},
};

/// The fields of a `-t-` extension in written order, from [`TransformedExtensionSpan::fields`](crate::extension::TransformedExtensionSpan::fields).
///
/// Each field is a separator and the subtags after it (`field = fsep 1*("-" 3*8alphanum)`, RFC 6497 section 2.2).
#[derive(Debug, Clone)]
pub struct FieldSplit<'a> {
    /// The text after the fields read so far; `None` once a text that is not a field stopped the iterator.
    input: Option<Input<'a>>,
}

/// One field of a `-t-` extension as [`FieldSplit`] reads it, with its separator and its subtags (`field`, RFC 6497 section 2.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FieldSpan<'a> {
    /// The field from its separator through its last subtag, as written.
    text: &'a str,
    /// The field separator, as written.
    separator: &'a str,
    /// The subtags after the separator, each led by `-`.
    subtags: &'a str,
}

impl<'a> FieldSplit<'a> {
    /// The fields in `fields`, each subtag led by `-`.
    pub(crate) fn new(fields: &'a str) -> FieldSplit<'a> {
        FieldSplit {
            input: Some(Input::new(fields)),
        }
    }
}

impl<'a> Iterator for FieldSplit<'a> {
    type Item = FieldSpan<'a>;

    fn next(&mut self) -> Option<FieldSpan<'a>> {
        let span = field.parse_next(self.input.as_mut()?).ok();
        if span.is_none() {
            self.input = None;
        }
        span
    }
}

impl FusedIterator for FieldSplit<'_> {}

impl<'a> FieldSpan<'a> {
    /// The field from its separator through its last subtag, as written, such as `m0-ungegn-2007`.
    #[must_use]
    pub const fn as_str(&self) -> &'a str {
        self.text
    }

    /// The field separator, as written, such as `m0`.
    #[must_use]
    pub const fn separator(&self) -> &'a str {
        self.separator
    }

    /// The subtags after the separator, each led by `-`, such as `-ungegn-2007`; never empty.
    #[must_use]
    pub const fn subtags(&self) -> &'a str {
        self.subtags
    }
}

/// `"-" field` with `field = fsep 1*("-" 3*8alphanum)`.
fn field<'i>(input: &mut Input<'i>) -> Result<FieldSpan<'i>, SubtagFailure> {
    preceded(separator, (field_separator_subtag, field_subtags).with_taken())
        .map(|((separator, subtags), text)| FieldSpan { text, separator, subtags })
        .parse_next(input)
}

/// `1*("-" 3*8alphanum)`, the subtags of a field after its separator.
pub(crate) fn field_subtags<'i>(input: &mut Input<'i>) -> Result<&'i str, SubtagFailure> {
    repeat::<_, _, (), _, _>(1.., preceded(separator, value_subtag)).take().parse_next(input)
}

#[cfg(test)]
mod tests {
    extern crate std;

    use crate::extension::{FieldSpan, FieldSplit};
    use std::vec::Vec;

    /// Each field of `fields` as its separator and its subtags, each subtag led by `-`, in written order.
    fn read(fields: &str) -> Vec<(&str, &str)> {
        FieldSplit::new(fields)
            .map(|field: FieldSpan<'_>| (field.separator(), field.subtags()))
            .collect()
    }

    #[test]
    fn each_field_is_a_separator_and_the_subtags_up_to_the_next_separator() {
        assert_eq!(read("-m0-xxx-v21a-2007-H0-hybrid"), [("m0", "-xxx-v21a-2007"), ("H0", "-hybrid")]);
    }

    #[test]
    fn a_separator_without_subtags_stops_the_reading() {
        assert_eq!(read("-m0-ungegn-k0"), [("m0", "-ungegn")]);
    }

    #[test]
    fn an_empty_span_has_no_fields() {
        assert_eq!(read(""), []);
    }
}
