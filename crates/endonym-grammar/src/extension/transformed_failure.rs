//! Where a `-t-` parse stopped and why.

use crate::subtag::subtag_failure::SubtagFailure;

/// Where a `-t-` parse stopped and why.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TransformedFailure {
    /// Byte offset of the subtag the parse stopped at, or the length of the input when a field ended there without subtags.
    offset: usize,
    /// Why the parse stopped there.
    cause: TransformedCause,
}

/// Why a `-t-` parse stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TransformedCause {
    /// The subtag at the offset fits nothing where it stands; its length tells which defect it is.
    Unexpected,
    /// The field separator at this byte offset has no subtags after it.
    EmptyField {
        /// Byte offset of the field separator.
        separator: usize,
    },
    /// The field separator at the offset repeats an earlier one.
    DuplicateFieldSeparator,
}

impl TransformedFailure {
    /// A failure at `offset` with `cause`.
    pub(crate) const fn new(offset: usize, cause: TransformedCause) -> TransformedFailure {
        TransformedFailure { offset, cause }
    }

    /// Byte offset where the parse stopped.
    pub(crate) const fn offset(self) -> usize {
        self.offset
    }

    /// Why the parse stopped.
    pub(crate) const fn cause(self) -> TransformedCause {
        self.cause
    }
}

// A derive would wrap the failure; this one moves its offset over and names the cause.
impl From<SubtagFailure> for TransformedFailure {
    fn from(failure: SubtagFailure) -> TransformedFailure {
        TransformedFailure::new(failure.offset(), TransformedCause::Unexpected)
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        extension::transformed_failure::{TransformedCause, TransformedFailure},
        subtag::subtag_failure::SubtagFailure,
    };

    #[test]
    fn a_subtag_failure_is_an_unexpected_subtag_at_its_offset() {
        let failure = TransformedFailure::from(SubtagFailure::new(4));
        assert_eq!((failure.offset(), failure.cause()), (4, TransformedCause::Unexpected));
    }
}
