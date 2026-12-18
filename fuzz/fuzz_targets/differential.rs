//! Parses any text with endonym, oxilangtag 0.1.6 and langtag 1.1.0, and checks that the three agree on which texts are well-formed language tags, except where a difference listed in `known_difference` explains the disagreement.
#![no_main]

use endonym_grammar::tag::{MAX_LENGTH, parse_language_tag};
use langtag::LangTag;
use libfuzzer_sys::fuzz_target;
use oxilangtag::LanguageTag;

fuzz_target!(|text: &str| {
    let endonym = parse_language_tag(text).is_ok();
    let oxilangtag = LanguageTag::parse(text).is_ok();
    let langtag = LangTag::new(text).is_ok();
    if endonym != oxilangtag || endonym != langtag {
        assert!(
            known_difference(text).is_some(),
            "{text:?}: endonym {endonym}, oxilangtag {oxilangtag}, langtag {langtag}"
        );
    }
});

/// A disagreement between the three crates that is understood and recorded.
#[derive(Debug, Clone, Copy)]
enum Difference {
    /// endonym refuses a text longer than the 65,535 bytes a layout addresses, as RFC 5646 section 4.4.1 asks an implementation to document; the other two have no limit.
    LengthLimit,
}

/// The recorded difference that explains a disagreement on `text`, if one does.
fn known_difference(text: &str) -> Option<Difference> {
    (text.len() > MAX_LENGTH).then_some(Difference::LengthLimit)
}
