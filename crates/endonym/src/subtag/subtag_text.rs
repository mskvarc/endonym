//! The one place subtag values are built, from the text of a subtag the grammar has checked and in the case RFC 5646 section 2.1.1 recommends.

use core::{cmp::Ordering, fmt, str};

/// The bits of an ASCII byte. Every text these functions receive is a checked subtag of ASCII letters and digits only, which the mask leaves unchanged, but it keeps the text ASCII whatever it is given.
const ASCII: u8 = 0x7F;

/// The text of a subtag value, at most `N` ASCII characters in one case, followed by zero bytes up to `N`.
///
/// The zero bytes sort before every other byte, so the order of the bytes is the order of the text.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct SubtagText<const N: usize>([u8; N]);

/// The case a subtag value holds its text in.
#[derive(Clone, Copy)]
enum Case {
    /// Every letter lowercase.
    Lower,
    /// Every letter uppercase.
    Upper,
    /// The first letter uppercase and the rest lowercase.
    Title,
}

impl<const N: usize> SubtagText<N> {
    /// The first `N` bytes of `text` in `case`, each masked to the bits of an ASCII byte, so the text is ASCII. The loop takes `N` steps whatever the length of `text`, so it unrolls.
    const fn new(text: &str, case: Case) -> SubtagText<N> {
        let mut bytes = [0; N];
        let mut slots: &mut [u8] = &mut bytes;
        let mut rest = text.as_bytes();
        while let [slot, others @ ..] = slots {
            if let [byte, after @ ..] = rest {
                let byte = *byte & ASCII;
                *slot = match case {
                    Case::Upper => byte.to_ascii_uppercase(),
                    Case::Lower | Case::Title => byte.to_ascii_lowercase(),
                };
                rest = after;
            }
            slots = others;
        }
        if let (Case::Title, [first, ..]) = (case, bytes.as_mut_slice()) {
            *first = first.to_ascii_uppercase();
        }
        SubtagText(bytes)
    }

    /// The bytes of the text, without the zero bytes after it.
    pub(crate) const fn as_bytes(&self) -> &[u8] {
        let mut bytes = self.0.as_slice();
        while let [text @ .., 0] = bytes {
            bytes = text;
        }
        bytes
    }

    /// The text.
    #[expect(unsafe_code, reason = "the bytes are ASCII, so they are UTF-8 without a check on every read")]
    pub(crate) const fn as_str(&self) -> &str {
        // Sound, because `new`, the one constructor, writes only ASCII bytes and fills the rest with zero bytes, so every byte is ASCII and therefore UTF-8.
        unsafe { str::from_utf8_unchecked(self.as_bytes()) }
    }
}

// Compares byte by byte in line, where the derive calls `memcmp` for a byte array, a call that costs more than comparing at most eight bytes.
impl<const N: usize> Ord for SubtagText<N> {
    fn cmp(&self, other: &SubtagText<N>) -> Ordering {
        self.0.iter().cmp(other.0.iter())
    }
}

impl<const N: usize> PartialOrd for SubtagText<N> {
    fn partial_cmp(&self, other: &SubtagText<N>) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

// Shows the text, where a derive would show every byte and the zero bytes after the text.
impl<const N: usize> fmt::Debug for SubtagText<N> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_str(), formatter)
    }
}

/// `text`, a checked subtag of at most `N` characters, in lowercase.
pub(crate) const fn lowercase<const N: usize>(text: &str) -> SubtagText<N> {
    SubtagText::new(text, Case::Lower)
}

/// `text`, a checked subtag of at most `N` characters, in uppercase.
pub(crate) const fn uppercase<const N: usize>(text: &str) -> SubtagText<N> {
    SubtagText::new(text, Case::Upper)
}

/// `text`, a checked subtag of at most `N` characters, in titlecase, with the first letter uppercase and the rest lowercase.
pub(crate) const fn titlecase<const N: usize>(text: &str) -> SubtagText<N> {
    SubtagText::new(text, Case::Title)
}

/// `character`, a checked singleton, in lowercase.
pub(crate) const fn lowercase_character(character: char) -> SubtagText<1> {
    let mut buffer = [0; 4];
    lowercase(character.encode_utf8(&mut buffer))
}

#[cfg(test)]
mod tests {
    use crate::subtag::subtag_text::{lowercase, lowercase_character, titlecase, uppercase};
    use alloc::format;

    #[test]
    fn each_case_of_rfc_5646_section_2_1_1_is_built() {
        assert_eq!(lowercase::<8>("ROZAJ").as_str(), "rozaj");
        assert_eq!(uppercase::<3>("us").as_str(), "US");
        assert_eq!(uppercase::<3>("419").as_str(), "419");
        assert_eq!(titlecase::<4>("lATN").as_str(), "Latn");
        assert_eq!(lowercase_character('U').as_str(), "u");
    }

    #[test]
    fn a_text_shorter_than_its_room_keeps_its_length() {
        assert_eq!(lowercase::<8>("EN").as_bytes(), b"en");
        assert_eq!(lowercase::<8>("abcdefgh").as_bytes(), b"abcdefgh");
        assert_eq!(lowercase::<8>("").as_str(), "");
    }

    #[test]
    fn texts_order_as_strings_do() {
        assert!(lowercase::<8>("de") < lowercase::<8>("deu"));
        assert!(lowercase::<8>("deu") < lowercase::<8>("en"));
        assert!(uppercase::<3>("419") < uppercase::<3>("AA"));
    }

    /// The text stays ASCII, so `as_str` stays sound, even for input no grammar would pass.
    #[test]
    fn a_text_outside_ascii_is_masked_into_ascii_and_cut_to_its_room() {
        assert!(lowercase::<8>("é-ü").as_bytes().is_ascii());
        assert!(titlecase::<4>("ÿÿ").as_str().is_ascii());
        assert_eq!(lowercase::<3>("abcdef").as_str(), "abc");
    }

    #[test]
    fn debug_shows_the_text() {
        assert_eq!(format!("{:?}", titlecase::<4>("latn")), "\"Latn\"");
    }
}
