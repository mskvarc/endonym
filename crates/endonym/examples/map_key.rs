//! How do I keep texts in a map and find the one for a language?
//!
//! Use the `LanguageTag` as the key. Two tags are the same key when they differ only in upper and lower case, and a `TagKey` finds one without parsing or allocating. If the map doesn't have a language, try the shorter ranges that `lookup_candidates` gives you.
//!
//! Don't use a `String` as the key. `en-GB` and `en-gb` are the same tag, but they are two different strings.

use endonym::{
    range::{BasicRange, LookupTrim},
    tag::{LanguageTag, TagKey},
};
use std::{collections::HashMap, error::Error};

/// The text for the language `wanted`, or for the next shorter one that the map has.
fn text<'a>(texts: &HashMap<LanguageTag, &'a str>, wanted: &BasicRange) -> Option<&'a str> {
    wanted
        .lookup_candidates(LookupTrim::DropExtensionsAndPrivateUse)
        .find_map(|candidate| texts.get(TagKey::new(candidate.as_str())).copied())
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut greetings: HashMap<LanguageTag, &str> = HashMap::new();
    greetings.insert("en".parse()?, "Hello");
    greetings.insert("de".parse()?, "Hallo");
    greetings.insert("de-CH".parse()?, "Grüezi");

    assert_eq!(greetings.get(TagKey::new("DE-ch")), Some(&"Grüezi"));
    assert_eq!(text(&greetings, &"de-CH-1996".parse()?), Some("Grüezi"));
    assert_eq!(text(&greetings, &"de-AT-u-co-phonebk".parse()?), Some("Hallo"));
    assert_eq!(text(&greetings, &"sl".parse()?), None);

    // The same tag in another case replaces the entry.
    assert_eq!(greetings.insert("EN".parse()?, "Hi"), Some("Hello"));

    let strings = HashMap::from([(String::from("de-CH"), "Grüezi")]);
    assert_eq!(strings.get("de-ch"), None);
    Ok(())
}
