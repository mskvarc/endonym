use endonym::{
    subtag::Region,
    tag::{Grandfathered, LanguageTag, StructureError},
};

/// A normal tag as a `const` item, read through its components at runtime.
const BRITISH_ENGLISH: LanguageTag<&'static str> = endonym::tag!("en-GB");
/// A grandfathered tag written in uppercase as a `static` item, which keeps the case written.
static KLINGON: LanguageTag<&str> = endonym::tag!("I-KLINGON");
/// RFC 5646 section 2.2.5 rule 5 makes a repeated variant invalid, but the tag is well-formed, so it builds as it parses.
const REPEATED_VARIANT: LanguageTag<&str> = endonym::tag!("de-1996-1996");

/// Reads each item back as a parse of its text would.
fn main() {
    assert_eq!(BRITISH_ENGLISH.region(), "GB".parse::<Region>().ok());
    assert_eq!(BRITISH_ENGLISH.as_str(), "en-GB");
    assert_eq!(KLINGON.as_grandfathered(), Some(Grandfathered::IKlingon));
    assert_eq!(KLINGON.canonical_case().to_string(), "i-klingon");
    assert!(matches!(REPEATED_VARIANT.check_structure(), Err(StructureError::DuplicateVariant { offset: 8, .. })));
}
