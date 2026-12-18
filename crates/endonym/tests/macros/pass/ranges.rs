use endonym::range::{BasicRange, ExtendedRange};

/// `de-a` is a basic range, though not a well-formed tag (RFC 4647 section 2.1).
const GERMAN_WITH_SINGLETON: BasicRange<&str> = endonym::basic_range!("de-a");
/// The `de-*-DE` of RFC 4647 section 3.3.2 as a `static` extended range.
static GERMAN_IN_GERMANY: ExtendedRange<&str> = endonym::extended_range!("de-*-DE");

/// Reads each range back and matches it as a parse of its text would.
fn main() {
    assert_eq!(GERMAN_WITH_SINGLETON.as_str(), "de-a");
    assert!(GERMAN_IN_GERMANY.matches(&endonym::tag!("de-Latn-DE")));
    assert!(!GERMAN_IN_GERMANY.matches(&endonym::tag!("de-x-DE")));
}
