//! The region subtag.

use crate::{
    subtag::{subtag_text, subtag_text::SubtagText, subtag_value::subtag_value},
    tag::ParseError,
};
use endonym_grammar::subtag::region;

/// A region subtag (RFC 5646 section 2.2.4) of two letters, such as `US`, held in uppercase, or of three digits, such as `419`.
///
/// The value holds the case RFC 5646 section 2.1.1 recommends, so equality, ordering and hashing ignore the case the subtag was written in.
///
/// ```
/// use endonym::subtag::Region;
///
/// let region: Region = "gb".parse()?;
/// assert_eq!(region.as_str(), "GB");
/// assert!("419".parse::<Region>()?.is_un_m49());
/// assert!("GBR".parse::<Region>().is_err());
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Region(SubtagText<3>);

impl Region {
    /// The region subtag `text`, which the grammar has checked.
    pub(crate) const fn from_checked(text: &str) -> Region {
        Region(subtag_text::uppercase(text))
    }

    /// The subtag in uppercase.
    #[must_use]
    pub const fn as_str(&self) -> &str {
        self.0.as_str()
    }

    /// Whether the subtag is `AA`, `ZZ`, or lies in `QM..QZ` or `XA..XZ`, the codes RFC 5646 section 2.2.4 reserves for private use.
    ///
    /// ```
    /// use endonym::subtag::Region;
    ///
    /// assert!("QM".parse::<Region>()?.is_private_use());
    /// assert!(!"QL".parse::<Region>()?.is_private_use());
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn is_private_use(self) -> bool {
        matches!(self.0.as_bytes(), [b'A', b'A'] | [b'Q', b'M'..=b'Z'] | [b'X', b'A'..=b'Z'] | [b'Z', b'Z'])
    }

    /// Whether the subtag is three digits, a UN M.49 area code (RFC 5646 section 2.2.4) such as `419` for Latin America and the Caribbean.
    #[must_use]
    pub const fn is_un_m49(self) -> bool {
        matches!(self.0.as_bytes(), [b'0'..=b'9', b'0'..=b'9', b'0'..=b'9'])
    }
}

subtag_value!(Region, region, ParseError, "region subtag", "neither two letters nor three digits");

#[cfg(test)]
mod tests {
    use crate::{
        subtag::Region,
        tag::{Expected, ParseError, ParseErrorKind},
    };

    #[test]
    fn a_region_is_held_in_uppercase() -> Result<(), ParseError> {
        assert_eq!("us".parse::<Region>()?.as_str(), "US");
        assert_eq!("419".parse::<Region>()?.as_str(), "419");
        Ok(())
    }

    #[test]
    fn a_text_of_another_shape_is_refused() {
        for text in ["U", "USA", "41", "4190", "U1"] {
            assert!(
                matches!(text.parse::<Region>().map_err(|error| error.kind()), Err(ParseErrorKind::Misplaced { expected }) if expected.contains(Expected::Region) && expected.len() == 1),
                "{text}"
            );
        }
    }

    #[test]
    fn the_private_use_codes_are_aa_qm_to_qz_xa_to_xz_and_zz() -> Result<(), ParseError> {
        for text in ["AA", "qm", "QZ", "XA", "xz", "ZZ"] {
            assert!(text.parse::<Region>()?.is_private_use(), "{text}");
        }
        for text in ["AB", "QL", "ZY", "US", "419"] {
            assert!(!text.parse::<Region>()?.is_private_use(), "{text}");
        }
        Ok(())
    }

    #[test]
    fn only_three_digits_are_a_un_m49_code() -> Result<(), ParseError> {
        assert!("419".parse::<Region>()?.is_un_m49());
        assert!(!"US".parse::<Region>()?.is_un_m49());
        Ok(())
    }

    #[test]
    fn a_region_equals_text_that_spells_it_in_any_case_from_either_side() -> Result<(), ParseError> {
        let region: Region = "gb".parse()?;
        assert!(region == "GB" && region == "gb" && "Gb" == region);
        assert!(region.eq("gB") && "gB".eq(&region));
        assert!(region != "GBR");
        assert_eq!(AsRef::<str>::as_ref(&region), "GB");
        Ok(())
    }
}
