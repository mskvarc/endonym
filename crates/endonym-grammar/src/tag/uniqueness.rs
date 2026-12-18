//! Repeated variants and singletons (RFC 5646 section 2.2.5 rule 5 and section 2.2.6 rule 3), found while a tag is parsed.

use crate::tag::SubtagUniqueness;

/// How many variants are compared per round of [`blocked_uniqueness`] in a tag of many variants, which is the size of its stack buffer of keys.
const VARIANT_BLOCK: usize = 64;

/// The most variants [`VariantSet`] compares one by one as they are parsed, in at most 28 comparisons; most tags with variants have one or two.
const PAIRWISE_VARIANTS: usize = 8;

/// The singletons the extensions of a tag have used so far, compared case-insensitively.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct SingletonSet(u128);

impl SingletonSet {
    /// Adds `singleton`, an ASCII alphanumeric, and reports whether an earlier extension used it.
    pub(crate) fn insert(&mut self, singleton: char) -> SubtagUniqueness {
        let bit = 1_u128.wrapping_shl(u32::from(singleton.to_ascii_lowercase()));
        let seen = self.0 & bit != 0;
        self.0 |= bit;
        if seen { SubtagUniqueness::Duplicated } else { SubtagUniqueness::Unique }
    }
}

/// The variants of a tag, compared case-insensitively while the tag is parsed.
///
/// Each of the first [`PAIRWISE_VARIANTS`] variants is compared with the ones before it as it is added, so the variants are read once. A tag with more variants is checked as a whole by [`blocked_uniqueness`].
#[derive(Debug, Clone, Copy)]
pub(crate) struct VariantSet {
    /// The keys of the first variants, in written order; zero past the variants added.
    keys: [u64; PAIRWISE_VARIANTS],
    /// How many variants were added.
    count: usize,
    /// Whether one of the first variants repeats an earlier one.
    uniqueness: SubtagUniqueness,
}

impl VariantSet {
    /// No variants yet.
    pub(crate) const fn new() -> VariantSet {
        VariantSet {
            keys: [0; PAIRWISE_VARIANTS],
            count: 0,
            uniqueness: SubtagUniqueness::Unique,
        }
    }

    /// Adds `variant`, the text of a variant subtag, the next in written order.
    pub(crate) fn insert(&mut self, variant: &str) {
        if let Some((earlier, [slot, ..])) = self.keys.split_at_mut_checked(self.count) {
            let key = key(variant.as_bytes());
            if earlier.contains(&key) {
                self.uniqueness = SubtagUniqueness::Duplicated;
            }
            *slot = key;
        }
        self.count = self.count.saturating_add(1);
    }

    /// Whether a variant repeats; `span` is the `*("-" variant)` text of the variants added.
    pub(crate) fn uniqueness(&self, span: &str) -> SubtagUniqueness {
        if self.count > PAIRWISE_VARIANTS {
            blocked_uniqueness(span)
        } else {
            self.uniqueness
        }
    }
}

/// Whether `span`, the `*("-" variant)` text of a well-formed tag, holds a variant twice, compared case-insensitively.
///
/// A tag of up to [`MAX_LENGTH`](crate::tag::MAX_LENGTH) bytes holds up to 13,107 variants, and comparing each with every earlier one would take some 86 million comparisons. Instead, the variants are packed into keys and taken a block at a time. Each block is sorted, checked for equal neighbours and searched for every variant before it. That costs about n²/128 searches in a stack buffer of 512 bytes.
fn blocked_uniqueness(span: &str) -> SubtagUniqueness {
    let mut later = keys(span);
    let mut earlier = 0;
    loop {
        let mut block = [0_u64; VARIANT_BLOCK];
        let loaded = block.iter_mut().zip(later.by_ref()).fold(0, |count, (slot, key)| {
            *slot = key;
            count + 1
        });
        if loaded == 0 {
            return SubtagUniqueness::Unique;
        }
        block.sort_unstable();
        let repeats_within = block.windows(2).any(|pair| matches!(pair, [left, right] if *left != 0 && left == right));
        let repeats_earlier = keys(span).take(earlier).any(|key| block.binary_search(&key).is_ok());
        if repeats_within || repeats_earlier {
            return SubtagUniqueness::Duplicated;
        }
        earlier += loaded;
    }
}

/// The variants of `span` as their keys, in written order.
fn keys(span: &str) -> impl Iterator<Item = u64> {
    span.as_bytes().split(|&byte| byte == b'-').filter(|variant| !variant.is_empty()).map(key)
}

/// A key that equals the key of another variant exactly when the variants are equal case-insensitively.
///
/// A key holds the lowercase bytes of `variant`, big-endian. A variant has at most eight characters and none of them is a zero byte, so no two variants share a key and no variant has the key zero, which pads a partly filled block.
fn key(variant: &[u8]) -> u64 {
    variant.iter().fold(0, |key, byte| (key << 8) | u64::from(byte.to_ascii_lowercase()))
}

#[cfg(test)]
mod tests {
    extern crate std;

    use crate::tag::{
        SubtagUniqueness,
        uniqueness::{SingletonSet, VariantSet},
    };
    use proptest::{collection::vec, prelude::*, sample::select};
    use std::{format, string::String, vec::Vec};

    /// Whether any two of `variants` are equal regardless of case, found by comparing every pair. [`VariantSet`] must give the same answer.
    fn naive_uniqueness(variants: &[String]) -> SubtagUniqueness {
        let repeated = variants
            .iter()
            .enumerate()
            .any(|(index, variant)| variants.iter().skip(index + 1).any(|other| other.eq_ignore_ascii_case(variant)));
        if repeated { SubtagUniqueness::Duplicated } else { SubtagUniqueness::Unique }
    }

    /// The uniqueness [`VariantSet`] finds for the variants of `span`, each led by `-`.
    fn variant_uniqueness(span: &str) -> SubtagUniqueness {
        let mut variants = VariantSet::new();
        span.split('-').skip(1).for_each(|variant| variants.insert(variant));
        variants.uniqueness(span)
    }

    /// `variants` written as a tag writes them, each led by `-`.
    fn span_of(variants: &[String]) -> String {
        variants.iter().flat_map(|variant| ["-", variant.as_str()]).collect()
    }

    #[test]
    fn no_variants_are_unique() {
        assert_eq!(variant_uniqueness(""), SubtagUniqueness::Unique);
    }

    #[test]
    fn a_variant_repeated_in_another_case_is_a_duplicate() {
        assert_eq!(variant_uniqueness("-rozaj-biske-ROZAJ"), SubtagUniqueness::Duplicated);
        assert_eq!(variant_uniqueness("-rozaj-biske-1994"), SubtagUniqueness::Unique);
    }

    #[test]
    fn variants_of_different_lengths_with_a_common_prefix_are_distinct() {
        assert_eq!(variant_uniqueness("-1abc-1abcd-1abcde"), SubtagUniqueness::Unique);
    }

    #[test]
    fn a_repeat_among_two_to_nine_variants_is_found_at_any_position() {
        for count in 2..=9 {
            let variants: Vec<String> = (0..count).map(|number| format!("{number:05}")).collect();
            assert_eq!(variant_uniqueness(&span_of(&variants)), SubtagUniqueness::Unique, "{count}");
            for repeated in 0..count - 1 {
                let with_repeat = format!("{}-{}", span_of(&variants), variants[repeated]);
                assert_eq!(variant_uniqueness(&with_repeat), SubtagUniqueness::Duplicated, "{count} {repeated}");
            }
        }
    }

    #[test]
    fn a_repeat_across_blocks_is_found() {
        let variants: Vec<String> = (0..200).map(|number| format!("{number:05}")).chain([String::from("00007")]).collect();
        assert_eq!(variant_uniqueness(&span_of(&variants)), SubtagUniqueness::Duplicated);
        assert_eq!(variant_uniqueness(&span_of(&variants[..200])), SubtagUniqueness::Unique);
    }

    #[test]
    fn singletons_repeat_case_insensitively() {
        let mut singletons = SingletonSet::default();
        assert_eq!(singletons.insert('a'), SubtagUniqueness::Unique);
        assert_eq!(singletons.insert('7'), SubtagUniqueness::Unique);
        assert_eq!(singletons.insert('A'), SubtagUniqueness::Duplicated);
        assert_eq!(singletons.insert('b'), SubtagUniqueness::Unique);
    }

    proptest! {
        #[test]
        fn blocked_check_agrees_with_comparing_every_pair(
            variants in vec(
                prop_oneof![
                    select(&["1abc", "1ABC", "2xyz", "rozaj", "ROZAJ", "biske", "nedis", "12345678"][..]).prop_map(String::from),
                    (0..1_000_u32).prop_map(|number| format!("1{number:03}")),
                ],
                0..300,
            )
        ) {
            prop_assert_eq!(variant_uniqueness(&span_of(&variants)), naive_uniqueness(&variants));
        }
    }
}
