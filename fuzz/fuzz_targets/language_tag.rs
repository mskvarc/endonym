//! Parses any text as a language tag and as each kind of subtag, and checks that nothing panics, that an accepted tag's layout lies within its text, and that a rejection points into the text.
#![no_main]

use endonym_grammar::{
    subtag,
    tag::{Layout, MAX_LENGTH, ParseError, parse_language_tag},
};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|text: &str| {
    match parse_language_tag(text) {
        Ok(layout) => check_layout(text, &layout),
        Err(error) => check_offset(text, error),
    }
    let validators = [
        subtag::language,
        subtag::extlang,
        subtag::script,
        subtag::region,
        subtag::variant,
        subtag::singleton,
        subtag::extension_subtag,
        subtag::private_use_subtag,
    ];
    for validator in validators {
        if let Err(error) = validator(text) {
            check_offset(text, error);
        }
    }
});

/// Every component lies within `text`, on character boundaries, and each starts where the one before ends.
fn check_layout(text: &str, layout: &Layout) {
    let spans = [
        layout.language(),
        layout.extlangs(),
        layout.script(),
        layout.region(),
        layout.variants(),
        layout.extensions(),
    ];
    let mut end = 0;
    for span in spans {
        assert_eq!(span.start, end, "{text:?}: {layout:?}");
        assert!(text.get(span.clone()).is_some(), "{text:?}: {layout:?}");
        end = span.end;
    }
}

/// The offset of a defect is a character boundary of `text`, or the length limit for a text past it.
fn check_offset(text: &str, error: ParseError) {
    let offset = error.offset();
    assert!(
        text.is_char_boundary(offset) || (offset == MAX_LENGTH && text.len() > MAX_LENGTH),
        "{text:?}: {error}"
    );
}
