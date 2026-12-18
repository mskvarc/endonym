//! The one place subtag values are built, from the text of a subtag the grammar has checked and in the case RFC 5646 section 2.1.1 recommends.

use tinystr::TinyAsciiStr;

/// The byte that stands in for one outside ASCII. Never written, because every text these functions receive is a checked subtag of ASCII letters and digits only.
const REPLACEMENT: u8 = b'?';

/// `text`, a checked subtag of at most `N` characters, in lowercase.
pub(crate) const fn lowercase<const N: usize>(text: &str) -> TinyAsciiStr<N> {
    TinyAsciiStr::from_utf8_lossy(text.as_bytes(), REPLACEMENT).to_ascii_lowercase()
}

/// `text`, a checked subtag of at most `N` characters, in uppercase.
pub(crate) const fn uppercase<const N: usize>(text: &str) -> TinyAsciiStr<N> {
    TinyAsciiStr::from_utf8_lossy(text.as_bytes(), REPLACEMENT).to_ascii_uppercase()
}

/// `text`, a checked subtag of at most `N` characters, in titlecase, with the first letter uppercase and the rest lowercase.
pub(crate) const fn titlecase<const N: usize>(text: &str) -> TinyAsciiStr<N> {
    TinyAsciiStr::from_utf8_lossy(text.as_bytes(), REPLACEMENT).to_ascii_titlecase()
}

/// `character`, a checked singleton, in lowercase.
pub(crate) const fn lowercase_character(character: char) -> TinyAsciiStr<1> {
    let mut buffer = [0; 4];
    lowercase(character.encode_utf8(&mut buffer))
}

#[cfg(test)]
mod tests {
    use crate::subtag::subtag_text::{lowercase, lowercase_character, titlecase, uppercase};

    #[test]
    fn each_case_of_rfc_5646_section_2_1_1_is_built() {
        assert_eq!(lowercase::<8>("ROZAJ").as_str(), "rozaj");
        assert_eq!(uppercase::<3>("us").as_str(), "US");
        assert_eq!(uppercase::<3>("419").as_str(), "419");
        assert_eq!(titlecase::<4>("lATN").as_str(), "Latn");
        assert_eq!(lowercase_character('U').as_str(), "u");
    }
}
