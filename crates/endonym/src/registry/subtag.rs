//! A subtag of one of the types the registry has subtag records for.

use crate::subtag::{Extlang, Language, Region, Script, Variant};
use core::fmt;

/// A subtag of one of the five types the registry records subtag by subtag (RFC 5646 section 3.1.3), as [`ValidityError`](crate::registry::ValidityError) and [`Advice`](crate::registry::Advice) name it.
///
/// `Display` gives the subtag alone, in the case RFC 5646 section 2.1.1 recommends.
///
/// Exhaustive, because RFC 5646 section 3.1.3 gives these five types of subtag record, beside the grandfathered and redundant tag records.
///
/// ```
/// use endonym::registry::Subtag;
///
/// let region = Subtag::Region("bu".parse()?);
/// assert_eq!(region.to_string(), "BU");
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Subtag {
    /// A primary language subtag, such as the `de` of `de-DE`.
    Language(Language),
    /// An extended language subtag, such as the `yue` of `zh-yue`.
    Extlang(Extlang),
    /// A script subtag, such as the `Latn` of `en-Latn`.
    Script(Script),
    /// A region subtag, such as the `BU` of `en-BU`.
    Region(Region),
    /// A variant subtag, such as the `1996` of `de-1996`.
    Variant(Variant),
}

impl fmt::Display for Subtag {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Subtag::Language(subtag) => fmt::Display::fmt(subtag, formatter),
            Subtag::Extlang(subtag) => fmt::Display::fmt(subtag, formatter),
            Subtag::Script(subtag) => fmt::Display::fmt(subtag, formatter),
            Subtag::Region(subtag) => fmt::Display::fmt(subtag, formatter),
            Subtag::Variant(subtag) => fmt::Display::fmt(subtag, formatter),
        }
    }
}

impl Subtag {
    /// The type of the subtag as prose, for messages.
    pub(crate) const fn type_name(self) -> &'static str {
        match self {
            Subtag::Language(_) => "language",
            Subtag::Extlang(_) => "extended language",
            Subtag::Script(_) => "script",
            Subtag::Region(_) => "region",
            Subtag::Variant(_) => "variant",
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{registry::Subtag, tag::ParseError};
    use alloc::string::ToString;

    #[test]
    fn a_subtag_shows_its_text_in_canonical_case() -> Result<(), ParseError> {
        assert_eq!(Subtag::Language("EN".parse()?).to_string(), "en");
        assert_eq!(Subtag::Script("latn".parse()?).to_string(), "Latn");
        assert_eq!(Subtag::Variant("1996".parse()?).type_name(), "variant");
        assert_eq!(Subtag::Extlang("yue".parse()?).type_name(), "extended language");
        Ok(())
    }
}
