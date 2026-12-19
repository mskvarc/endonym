//! A tag in the case RFC 5646 section 2.1.1 recommends.

use crate::tag::{LanguageTag, TagKind, TagText};
use alloc::string::String;
use core::fmt::{self, Display, Formatter, Write};
use endonym_grammar::tag::Layout;
use smol_str::ToSmolStr;

/// A language tag written in the case RFC 5646 section 2.1.1 recommends, without allocating unless a width or a precision is given. Every subtag is lowercase, except a script in titlecase and a two-letter region in uppercase, and a grandfathered tag is written as the registry spells it.
///
/// ```
/// use endonym::tag::LanguageTag;
///
/// let tag = LanguageTag::parse("EN-latn-us-X-PRIV")?;
/// assert_eq!(tag.canonical_case().to_string(), "en-Latn-US-x-priv");
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Copy)]
pub struct CanonicalCase<'a> {
    /// The tag as written.
    text: &'a str,
    /// Where the script and the region of a normal tag lie, and the kind of the tag.
    layout: Layout,
}

impl CanonicalCase<'_> {
    /// The character at byte `offset` of the text in its canonical case.
    ///
    /// The layout tells the script and the region apart, so no subtag is classified again. In a normal tag, a script is titlecase and a region uppercase, which changes nothing for a region of three digits. Everything else is lowercase, including subtags of two or four letters after a singleton, which RFC 5646 section 2.1.1 leaves lowercase.
    fn recased(&self, offset: usize, character: char) -> char {
        let script = self.layout.script();
        let first_letter_of_script = script.contains(&offset) && offset.checked_sub(script.start) == Some(1);
        if first_letter_of_script || self.layout.region().contains(&offset) {
            character.to_ascii_uppercase()
        } else {
            character.to_ascii_lowercase()
        }
    }
}

// Written character by character in its canonical case; a derive formats only the fields as they are. A width or a precision pads or cuts the whole text, which is written out first for it.
impl Display for CanonicalCase<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        if formatter.width().is_some() || formatter.precision().is_some() {
            let mut text = String::new();
            self.write_to(&mut text)?;
            return formatter.pad(&text);
        }
        self.write_to(formatter)
    }
}

// Shows the text in canonical case, where a derive would show the text as written and the layout.
impl fmt::Debug for CanonicalCase<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "CanonicalCase(\"{self}\")")
    }
}

impl CanonicalCase<'_> {
    /// Writes the tag in its canonical case to `out`.
    fn write_to(&self, out: &mut impl Write) -> fmt::Result {
        match self.layout.kind() {
            TagKind::Grandfathered(tag) => out.write_str(tag.as_str()),
            TagKind::Normal | TagKind::PrivateUse => self
                .text
                .char_indices()
                .try_for_each(|(offset, character)| out.write_char(self.recased(offset, character))),
        }
    }
}

impl<S: AsRef<str>> LanguageTag<S> {
    /// The tag in the case RFC 5646 section 2.1.1 recommends, written without allocating.
    ///
    /// ```
    /// use endonym::tag::LanguageTag;
    ///
    /// assert_eq!(
    ///     LanguageTag::parse("SGN-be-fr")?
    ///         .canonical_case()
    ///         .to_string(),
    ///     "sgn-BE-FR"
    /// );
    /// assert_eq!(
    ///     LanguageTag::parse("az-latn-x-latn")?
    ///         .canonical_case()
    ///         .to_string(),
    ///     "az-Latn-x-latn"
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn canonical_case(&self) -> CanonicalCase<'_> {
        CanonicalCase {
            text: self.as_str(),
            layout: self.layout(),
        }
    }

    /// The tag in the case RFC 5646 section 2.1.1 recommends, in the default storage.
    ///
    /// ```
    /// use endonym::tag::LanguageTag;
    ///
    /// assert_eq!(
    ///     LanguageTag::parse("mn-cyrl-mn")?
    ///         .to_canonical_case()
    ///         .as_str(),
    ///     "mn-Cyrl-MN"
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn to_canonical_case(&self) -> LanguageTag {
        LanguageTag::from_parts(TagText(self.canonical_case().to_smolstr()), self.layout())
    }
}

#[cfg(test)]
mod tests {
    use crate::tag::{LanguageTag, ParseError};
    use alloc::{
        format,
        string::{String, ToString},
    };

    /// The tag `text` written in the case RFC 5646 section 2.1.1 recommends.
    fn canonical_case(text: &str) -> Result<String, ParseError> {
        Ok(LanguageTag::<&str>::try_from(text)?.canonical_case().to_string())
    }

    #[test]
    fn the_examples_of_rfc_5646_section_2_1_1_take_their_canonical_case() -> Result<(), ParseError> {
        for (text, canonical) in [
            ("mn-cyrl-mn", "mn-Cyrl-MN"),
            ("en-ca-x-ca", "en-CA-x-ca"),
            ("SGN-be-fr", "sgn-BE-FR"),
            ("az-latn-x-latn", "az-Latn-x-latn"),
            ("EN-A-BBB-X-PRIV", "en-a-bbb-x-priv"),
            ("I-KLINGON", "i-klingon"),
        ] {
            assert_eq!(canonical_case(text)?, canonical, "{text}");
        }
        Ok(())
    }

    #[test]
    fn a_numeric_region_a_private_use_tag_and_a_regular_grandfathered_tag_take_their_case() -> Result<(), ParseError> {
        assert_eq!(canonical_case("ES-419")?, "es-419");
        assert_eq!(canonical_case("X-AB-Cdef")?, "x-ab-cdef");
        assert_eq!(canonical_case("ZH-MIN-NAN")?, "zh-min-nan");
        assert_eq!(canonical_case("en-gb-oed")?, "en-GB-oed");
        Ok(())
    }

    #[test]
    fn the_owned_canonical_case_keeps_the_layout() -> Result<(), ParseError> {
        let tag = LanguageTag::<&str>::try_from("ZH-hant-tw")?.to_canonical_case();
        assert_eq!(tag.as_str(), "zh-Hant-TW");
        assert_eq!(tag.script(), Some("Hant".parse()?));
        Ok(())
    }

    #[test]
    fn a_width_pads_the_tag_in_its_canonical_case() -> Result<(), ParseError> {
        let tag = LanguageTag::<&str>::try_from("EN-us")?;
        assert_eq!(format!("[{:<8}]", tag.canonical_case()), "[en-US   ]");
        assert_eq!(format!("[{:>8}]", tag.canonical_case()), "[   en-US]");
        assert_eq!(format!("[{:.2}]", tag.canonical_case()), "[en]");
        Ok(())
    }

    /// Under RFC 5646 section 2.1.1 only the script and region of the tag itself take titlecase and uppercase, and subtags after a singleton stay lowercase whatever their shape.
    #[test]
    fn extension_and_private_use_subtags_shaped_like_a_script_or_region_stay_lowercase() -> Result<(), ParseError> {
        assert_eq!(canonical_case("EN-A-LATN-US")?, "en-a-latn-us");
        assert_eq!(canonical_case("en-x-US-Latn")?, "en-x-us-latn");
        assert_eq!(canonical_case("EN-T-EN-LATN-US")?, "en-t-en-latn-us");
        Ok(())
    }
}
