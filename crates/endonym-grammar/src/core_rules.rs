//! The core rules of RFC 5234 appendix B.1 that the grammars of RFC 5646, RFC 4647 and the extensions build every subtag from.

/// `ALPHA`, an ASCII letter.
pub(crate) const fn is_alpha(character: char) -> bool {
    character.is_ascii_alphabetic()
}

/// `DIGIT`, an ASCII digit.
pub(crate) const fn is_digit(character: char) -> bool {
    character.is_ascii_digit()
}

/// `alphanum = (ALPHA / DIGIT)`, the characters every subtag is made of, which RFC 5646 section 2.1 defines over the two.
pub(crate) const fn is_alphanum(character: char) -> bool {
    character.is_ascii_alphanumeric()
}
