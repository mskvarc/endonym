//! Records put into the order lookups search them in, with a subtag or tag that two records register refused.

use crate::registry::LoadError;
use alloc::vec::Vec;
use core::cmp::Ordering;

/// `records`, each with the byte offset in the registry of the subtag or tag it registers, sorted by `order`.
///
/// # Errors
///
/// [`LoadError::RegisteredTwice`] when `overlap` finds that two records next to each other in that order register a subtag or tag in common, at the later of the two in the registry; of several such pairs, the one whose later record comes first.
pub(crate) fn sorted_without_overlap<R>(
    mut records: Vec<(R, usize)>,
    order: impl Fn(&R, &R) -> Ordering,
    overlap: impl Fn(&R, &R) -> bool,
) -> Result<Vec<R>, LoadError> {
    records.sort_by(|(left, _), (right, _)| order(left, right));
    let duplicate = records
        .windows(2)
        .filter_map(|pair| match pair {
            [(previous, previous_offset), (next, next_offset)] if overlap(previous, next) => Some((*previous_offset).max(*next_offset)),
            _neighbours => None,
        })
        .min();
    match duplicate {
        Some(offset) => Err(LoadError::RegisteredTwice { offset }),
        None => Ok(records.into_iter().map(|(record, _)| record).collect()),
    }
}
