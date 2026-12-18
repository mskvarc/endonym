//! The field separators a `-t-` extension has used so far, so that a repeat is found as it is read (RFC 6497 section 2.2, restriction c).

use crate::tag::SubtagUniqueness;

/// How many bits one word of the set holds.
const WORD_BITS: u32 = u128::BITS;

/// The bits of an ASCII letter that number it from 1 to 26, in either case.
const LETTER_MASK: u8 = 0x1f;

/// The bits of an ASCII digit that are its value.
const DIGIT_MASK: u8 = 0x0f;

/// The field separators read so far, compared case-insensitively, as one bit for each pair of a letter and a digit.
///
/// The bit of a separator is its letter's low five bits (1 to 26 in either case) times ten plus its digit's low four bits, which stays below 384 for any two bytes, so three words hold every bit without a check.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct FieldSeparatorSet {
    /// Bits 0 to 127.
    low: u128,
    /// Bits 128 to 255.
    middle: u128,
    /// Bits 256 to 383.
    high: u128,
}

impl FieldSeparatorSet {
    /// Adds `separator`, a checked field separator, and reports whether it was read before.
    pub(crate) fn insert(&mut self, separator: &str) -> SubtagUniqueness {
        let index = separator
            .bytes()
            .zip([LETTER_MASK, DIGIT_MASK])
            .fold(0_u32, |index, (byte, mask)| index * 10 + u32::from(byte & mask));
        let word = match index / WORD_BITS {
            0 => &mut self.low,
            1 => &mut self.middle,
            _beyond => &mut self.high,
        };
        let bit = 1_u128.wrapping_shl(index % WORD_BITS);
        let seen = *word & bit != 0;
        *word |= bit;
        if seen { SubtagUniqueness::Duplicated } else { SubtagUniqueness::Unique }
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use crate::{extension::field_separator_set::FieldSeparatorSet, tag::SubtagUniqueness};
    use std::string::String;

    #[test]
    fn a_separator_repeats_in_either_case() {
        let mut separators = FieldSeparatorSet::default();
        assert_eq!(separators.insert("m0"), SubtagUniqueness::Unique);
        assert_eq!(separators.insert("h0"), SubtagUniqueness::Unique);
        assert_eq!(separators.insert("m1"), SubtagUniqueness::Unique);
        assert_eq!(separators.insert("M0"), SubtagUniqueness::Duplicated);
    }

    #[test]
    fn every_pair_of_a_letter_and_a_digit_has_its_own_bit() {
        let mut separators = FieldSeparatorSet::default();
        let all = ('a'..='z').flat_map(|letter| ('0'..='9').map(move |digit| String::from_iter([letter, digit])));
        for separator in all.clone() {
            assert_eq!(separators.insert(&separator), SubtagUniqueness::Unique, "{separator}");
        }
        for separator in all {
            assert_eq!(separators.insert(&separator.to_ascii_uppercase()), SubtagUniqueness::Duplicated, "{separator}");
        }
    }
}
