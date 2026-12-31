//! How do I tell someone what is wrong with the language tag they typed?
//!
//! There are three questions, and each has its own function. `parse` checks the syntax, `validate` checks that the registry has every subtag, and `advise` says what RFC 5646 recommends against. The errors of the first two name the byte, so that you can mark the place.
//!
//! Don't stop after `parse`. `en-UK` has the right syntax, but the region code of the United Kingdom is `GB`, and only `validate` finds that.

use endonym::{
    registry::{Advice, BundledRegistry, advise, validate},
    tag::{LanguageTag, StructureError},
};

/// What to say about `text`, or `None` if it is valid and no part of it has a replacement. `advise` also has other advice, which is left out here.
fn explain(text: &str) -> Result<Option<String>, StructureError> {
    let tag = match LanguageTag::try_from(text) {
        Ok(tag) => tag,
        Err(error) => {
            // Many programs write a locale with an underscore.
            let meant = text.replace('_', "-");
            return Ok(Some(match LanguageTag::try_from(meant.as_str()) {
                Ok(meant) => format!("{error}. Did you mean {meant}?"),
                Err(_) => error.to_string(),
            }));
        }
    };
    if let Err(error) = validate(&BundledRegistry, &tag) {
        return Ok(Some(error.to_string()));
    }
    let advice = advise(&BundledRegistry, &tag)?;
    Ok(advice.iter().find_map(|advice| {
        let Advice::DeprecatedSubtag { subtag, preferred_value, .. } = advice else {
            return None;
        };
        preferred_value.map(|new| format!("{subtag} is deprecated, use {new}"))
    }))
}

fn main() -> Result<(), StructureError> {
    assert_eq!(explain("sr-Latn-RS")?, None);
    assert_eq!(explain("en_GB")?.as_deref(), Some("invalid character '_' at byte 2. Did you mean en-GB?"));
    assert_eq!(explain("en-UK")?.as_deref(), Some("region subtag `UK` at byte 3 is not in the registry"));
    assert_eq!(explain("iw-IL")?.as_deref(), Some("iw is deprecated, use he"));

    for text in ["en_GB", "en-", "en-UK", "iw-IL"] {
        println!("{text}: {}", explain(text)?.unwrap_or_default());
    }
    Ok(())
}
