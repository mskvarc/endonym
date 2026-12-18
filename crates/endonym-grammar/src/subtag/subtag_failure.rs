//! The winnow error type of the grammars that name a defect from the subtag where a parse stopped, which records the offset alone.

use crate::Input;
use core::fmt;
use winnow::{error::ParserError, stream::Location};

/// Where a parse stopped, at the start of the subtag no production took.
///
/// The range grammar and the extension grammars are sequences of subtags, each of one shape for its position, so the subtag at the offset and its position name the defect; no cause is carried.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SubtagFailure {
    /// Byte offset of the subtag the parse stopped at.
    offset: usize,
}

impl SubtagFailure {
    /// A failure at byte `offset`.
    pub(crate) const fn new(offset: usize) -> SubtagFailure {
        SubtagFailure { offset }
    }

    /// Byte offset of the subtag the parse stopped at.
    pub(crate) const fn offset(self) -> usize {
        self.offset
    }
}

impl<'i> ParserError<Input<'i>> for SubtagFailure {
    type Inner = Self;

    fn from_input(input: &Input<'i>) -> Self {
        SubtagFailure::new(input.current_token_start())
    }

    // winnow's default panics in debug builds when a combinator's precondition is broken; the grammar reports a failure instead.
    fn assert(input: &Input<'i>, _message: &'static str) -> Self
    where
        Input<'i>: fmt::Debug,
    {
        Self::from_input(input)
    }

    // The alternative that read further names the defect, because the other stopped at a subtag it could not start with.
    fn or(self, other: Self) -> Self {
        if other.offset > self.offset { other } else { self }
    }

    fn into_inner(self) -> Result<Self::Inner, Self> {
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use crate::{Input, subtag::subtag_failure::SubtagFailure};
    use winnow::error::ParserError;

    #[test]
    fn a_failure_is_at_the_current_offset_of_the_input() {
        assert_eq!(SubtagFailure::from_input(&Input::new("de")).offset(), 0);
    }

    #[test]
    fn the_failure_that_read_further_wins() {
        let near = SubtagFailure::new(0);
        let far = SubtagFailure::new(3);
        assert_eq!(near.or(far), far);
        assert_eq!(far.or(near), far);
    }
}
