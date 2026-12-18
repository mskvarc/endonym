//! The subtag types the registry keys its subtag records by, and the order its tables are searched in.

use crate::{
    registry::{LoadError, SubtagRange, field_value::FieldValue, lookup_order::sorted_without_overlap},
    subtag::{Extlang, Language, Region, Script, Variant},
    tag::StructureError,
};
use alloc::vec::Vec;

/// A subtag type with records of its own in the registry, which is language, extended language, script, region or variant.
pub(crate) trait SubtagValue: Copy + Ord + FieldValue {
    /// The subtag's length in characters, which every subtag of a range shares.
    fn length(self) -> usize;
}

/// Implements [`SubtagValue`] for a subtag type, and [`FieldValue`] with nothing to check beyond the grammar.
macro_rules! subtag_value {
    ($type:ident) => {
        impl FieldValue for $type {
            fn check(&self) -> Result<(), StructureError> {
                Ok(())
            }
        }

        impl SubtagValue for $type {
            fn length(self) -> usize {
                self.as_str().len()
            }
        }
    };
}

subtag_value!(Language);
subtag_value!(Extlang);
subtag_value!(Script);
subtag_value!(Region);
subtag_value!(Variant);

/// Where a record whose subtags start with `first` stands in a table. Subtags of one length stand together, as a range holds them, and each length is in subtag order.
fn lookup_key<T: SubtagValue>(first: T) -> (usize, T) {
    (first.length(), first)
}

/// Whether `range` holds `value`, which means `value` has its length and lies from its first subtag through its last.
pub(crate) fn contains<T: SubtagValue>(range: SubtagRange<T>, value: T) -> bool {
    range.first().length() == value.length() && range.first() <= value && value <= range.last()
}

/// The record of `records` whose subtags, read by `subtags`, hold `value`; `records` is in lookup order, and no subtag is in two records.
pub(crate) fn find<T: SubtagValue, R>(records: &[R], subtags: impl Fn(&R) -> SubtagRange<T>, value: T) -> Option<&R> {
    let after = records.partition_point(|record| lookup_key(subtags(record).first()) <= lookup_key(value));
    records.get(after.checked_sub(1)?).filter(|record| contains(subtags(record), value))
}

/// `records`, each with the byte offset of its subtags in the registry, in lookup order.
///
/// # Errors
///
/// [`LoadError::RegisteredTwice`] at the later of two records that hold a subtag in common.
pub(crate) fn into_lookup_order<T: SubtagValue, R>(records: Vec<(R, usize)>, subtags: impl Fn(&R) -> SubtagRange<T>) -> Result<Vec<R>, LoadError> {
    sorted_without_overlap(
        records,
        |left, right| lookup_key(subtags(left).first()).cmp(&lookup_key(subtags(right).first())),
        |previous, next| contains(subtags(previous), subtags(next).first()),
    )
}

#[cfg(test)]
mod tests {
    use crate::{
        registry::{
            LoadError,
            SubtagRange,
            subtag_value::{contains, find, into_lookup_order},
        },
        subtag::Language,
    };
    use alloc::vec::Vec;

    /// The range of language subtags from `first` through `last`.
    fn range(first: &str, last: &str) -> anyhow::Result<SubtagRange<Language>> {
        Ok(SubtagRange::new(first.parse()?, last.parse()?))
    }

    #[test]
    fn a_range_holds_the_subtags_of_its_length_between_its_ends() -> anyhow::Result<()> {
        let private_use = range("qaa", "qtz")?;
        for text in ["qaa", "qab", "qmz", "qtz"] {
            assert!(contains(private_use, text.parse()?), "{text}");
        }
        for text in ["qua", "pzz", "qaaa", "qb"] {
            assert!(!contains(private_use, text.parse()?), "{text}");
        }
        Ok(())
    }

    #[test]
    fn a_lookup_finds_a_subtag_alone_or_in_a_range_and_nothing_between() -> anyhow::Result<()> {
        let records = into_lookup_order(
            Vec::from([
                (range("qu", "qu")?, 0),
                (range("qaa", "qtz")?, 1),
                (range("en", "en")?, 2),
                (range("qaaa", "qaaa")?, 3),
            ]),
            |record| *record,
        )?;
        let first = |text: &str| -> anyhow::Result<Option<Language>> { Ok(find(&records, |record| *record, text.parse()?).map(SubtagRange::first)) };
        assert_eq!(first("qab")?, Some("qaa".parse()?));
        assert_eq!(first("qu")?, Some("qu".parse()?));
        assert_eq!(first("qaaa")?, Some("qaaa".parse()?));
        assert_eq!(first("en")?, Some("en".parse()?));
        assert_eq!(first("qua")?, None);
        assert_eq!(first("de")?, None);
        Ok(())
    }

    #[test]
    fn a_subtag_two_records_hold_is_refused_at_the_later_record() -> anyhow::Result<()> {
        let refused = into_lookup_order(Vec::from([(range("qaa", "qtz")?, 10), (range("qbc", "qbc")?, 20)]), |record| *record);
        assert!(matches!(refused, Err(LoadError::RegisteredTwice { offset: 20 })));
        let repeated = into_lookup_order(Vec::from([(range("en", "en")?, 5), (range("en", "en")?, 9)]), |record| *record);
        assert!(matches!(repeated, Err(LoadError::RegisteredTwice { offset: 9 })));
        Ok(())
    }
}
