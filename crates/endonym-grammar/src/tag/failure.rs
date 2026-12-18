//! The winnow error types of the tag grammar, which record the offset where a parse stopped and the cause, or nothing at all.

use crate::{
    Input,
    tag::{Expected, ExpectedSet},
};
use core::{cmp::Ordering, fmt};
use winnow::{
    Parser,
    error::{AddContext, ParserError},
    stream::{Location, Stream},
};

/// The error the rules of the tag grammar fail with, either [`Failure`], which records where a parse stopped and why, or `()`, which records nothing.
///
/// A text is read with `()` first, so a well-formed tag pays for no diagnosis, and only a refused text is read again with [`Failure`]. Both readings take the same path through the same rules, since no rule decides anything from what a failure records.
pub(crate) trait TagFailure<'i>: ParserError<Input<'i>> + AddContext<Input<'i>, Expected> + Copy {
    /// A failure at byte `offset` because of `cause`.
    fn defect(offset: usize, cause: Cause) -> Self;

    /// A failure at the offset of this one, because of `cause` instead.
    #[must_use]
    fn with_cause(self, cause: Cause) -> Self;
}

impl TagFailure<'_> for Failure {
    fn defect(offset: usize, cause: Cause) -> Failure {
        Failure::new(offset, cause)
    }

    fn with_cause(self, cause: Cause) -> Failure {
        Failure::new(self.offset, cause)
    }
}

impl TagFailure<'_> for () {
    fn defect(_offset: usize, _cause: Cause) {}

    fn with_cause(self, _cause: Cause) {}
}

/// Where a parse stopped and why.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Failure {
    /// Byte offset where the parse stopped. It is the start of the subtag no production took, or the length of the input when the input ended where a subtag was required.
    offset: usize,
    /// Why the parse stopped there.
    cause: Cause,
}

/// Why a parse stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Cause {
    /// The subtag at the offset is none of the expected items.
    Unexpected(ExpectedSet),
    /// The subtag at the offset would be a fourth extended language subtag, and the `extlang` production of RFC 5646 section 2.1 has three.
    TooManyExtlangs,
    /// The extension whose singleton is at this byte offset has no subtags.
    EmptyExtension {
        /// Byte offset of the singleton.
        singleton: usize,
    },
    /// The private use section whose `x` is at this byte offset has no subtags.
    EmptyPrivateUse {
        /// Byte offset of the `x`.
        singleton: usize,
    },
    /// The input is longer than the offsets of a layout can address.
    TooLong,
}

impl Cause {
    /// The cause of a subtag that only `expected` would have accepted.
    pub(crate) const fn expected(expected: Expected) -> Cause {
        Cause::Unexpected(ExpectedSet::only(expected))
    }

    /// The cause at an offset where two failures meet. Their expectations unite, and a structural defect outweighs expectations.
    const fn or(self, other: Cause) -> Cause {
        match (self, other) {
            (Cause::Unexpected(left), Cause::Unexpected(right)) => Cause::Unexpected(left.union(right)),
            (Cause::Unexpected(_), defect @ (Cause::TooManyExtlangs | Cause::EmptyExtension { .. } | Cause::EmptyPrivateUse { .. } | Cause::TooLong))
            | (defect @ (Cause::TooManyExtlangs | Cause::EmptyExtension { .. } | Cause::EmptyPrivateUse { .. } | Cause::TooLong), _) => defect,
        }
    }
}

impl Failure {
    /// A failure at `offset` with `cause`.
    pub(crate) const fn new(offset: usize, cause: Cause) -> Failure {
        Failure { offset, cause }
    }

    /// Byte offset where the parse stopped.
    pub(crate) const fn offset(self) -> usize {
        self.offset
    }

    /// Why the parse stopped.
    pub(crate) const fn cause(self) -> Cause {
        self.cause
    }

    /// The failure that got farther into the input; at the same offset, one with both causes.
    fn farther(self, other: Failure) -> Failure {
        match self.offset.cmp(&other.offset) {
            Ordering::Greater => self,
            Ordering::Less => other,
            Ordering::Equal => Failure::new(self.offset, self.cause.or(other.cause)),
        }
    }
}

impl<'i> ParserError<Input<'i>> for Failure {
    type Inner = Self;

    // Expects nothing yet, because the production that called the failing primitive adds what it expected through `Parser::context`.
    fn from_input(input: &Input<'i>) -> Self {
        Failure::new(input.current_token_start(), Cause::Unexpected(ExpectedSet::default()))
    }

    // winnow's default panics in debug builds when a combinator's precondition is broken; the grammar reports a failure instead.
    fn assert(input: &Input<'i>, _message: &'static str) -> Self
    where
        Input<'i>: fmt::Debug,
    {
        Self::from_input(input)
    }

    fn or(self, other: Self) -> Self {
        self.farther(other)
    }

    fn into_inner(self) -> Result<Self::Inner, Self> {
        Ok(self)
    }
}

impl<'i> AddContext<Input<'i>, Expected> for Failure {
    // A structural defect already says more than what was expected at its offset.
    fn add_context(self, _input: &Input<'i>, _token_start: &<Input<'i> as Stream>::Checkpoint, context: Expected) -> Self {
        match self.cause {
            Cause::Unexpected(expected) => Failure::new(self.offset, Cause::Unexpected(expected.with(context))),
            Cause::TooManyExtlangs | Cause::EmptyExtension { .. } | Cause::EmptyPrivateUse { .. } | Cause::TooLong => self,
        }
    }
}

/// The farthest failure among the optional parts a rule has tried so far.
///
/// winnow's `opt` and `repeat` drop the failure of a part that turns out to be absent. When the tag fails later, those parts are what the grammar would have accepted at the offending subtag, so rules try optional parts through this type, which keeps their failures.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Farthest<E>(Option<E>);

impl<'i, E> Farthest<E>
where
    E: TagFailure<'i>,
{
    /// No failure kept yet.
    pub(crate) const fn new() -> Farthest<E> {
        Farthest(None)
    }

    /// Runs `part` as an optional part. On failure it restores the input, keeps the failure and returns `None`.
    ///
    /// At the end of the input every part is absent, and nothing is kept. The tag grammar accepts the end wherever it tries an optional part, so a failure there never reaches an error. The only failures that can follow at that offset are structural, and those outweigh expectations.
    #[inline]
    pub(crate) fn attempt<O>(&mut self, input: &mut Input<'i>, mut part: impl Parser<Input<'i>, O, E>) -> Option<O> {
        if input.is_empty() {
            return None;
        }
        let start = input.checkpoint();
        match part.parse_next(input) {
            Ok(output) => Some(output),
            Err(failure) => {
                input.reset(&start);
                *self = Farthest(Some(self.or(failure)));
                None
            }
        }
    }

    /// Runs `part` as many times as it succeeds, keeps the failure that ends the run, and returns the text the run took.
    #[inline]
    pub(crate) fn repeat<O>(&mut self, input: &mut Input<'i>, mut part: impl Parser<Input<'i>, O, E>) -> Result<&'i str, E> {
        (|input: &mut Input<'i>| {
            while self.attempt(input, part.by_ref()).is_some() {}
            Ok::<(), E>(())
        })
        .take()
        .parse_next(input)
    }

    /// The farther of `failure` and the failure kept so far.
    pub(crate) fn or(self, failure: E) -> E {
        self.0.map_or(failure, |kept| kept.or(failure))
    }
}

#[cfg(test)]
mod tests {
    use crate::tag::{
        Expected,
        ExpectedSet,
        failure::{Cause, Failure},
    };

    #[test]
    fn the_farther_failure_wins() {
        let near = Failure::new(3, Cause::expected(Expected::Script));
        let far = Failure::new(7, Cause::expected(Expected::Variant));
        assert_eq!(near.farther(far), far);
        assert_eq!(far.farther(near), far);
    }

    #[test]
    fn failures_at_one_offset_unite_their_expectations() {
        let variant = Failure::new(7, Cause::expected(Expected::Variant));
        let end = Failure::new(7, Cause::expected(Expected::End));
        let expected: ExpectedSet = [Expected::Variant, Expected::End].into_iter().collect();
        assert_eq!(variant.farther(end), Failure::new(7, Cause::Unexpected(expected)));
    }

    #[test]
    fn a_structural_defect_outweighs_expectations_at_its_offset() {
        let defect = Failure::new(5, Cause::EmptyExtension { singleton: 3 });
        let expectation = Failure::new(5, Cause::expected(Expected::Singleton));
        assert_eq!(defect.farther(expectation), defect);
        assert_eq!(expectation.farther(defect), defect);
    }
}
