//! How do I read the calendar or the sort order that a reader asks for?
//!
//! A tag can carry such settings in its `-u-` extension, for example `ca` for the calendar and `co` for the order when sorting. `unicode_extension` reads it, and `keyword` finds a setting by its key.
//!
//! Don't search the text for `-u-ca-`. In `en-x-u-ca-roc`, everything after the `x` is private and isn't a setting. A tag can also have a broken extension. `parse` accepts it, because only `unicode_extension` knows the rules of that extension.

use endonym::{
    extension::{Key, UnicodeParseError},
    tag::LanguageTag,
};
use std::error::Error;

/// The value of the setting `key`, if `tag` has it. For a setting without a value, that is `true`.
fn setting(tag: &LanguageTag, key: Key) -> Result<Option<String>, UnicodeParseError> {
    let keyword = tag.unicode_extension()?.and_then(|extension| extension.keyword(key));
    Ok(keyword.map(|keyword| {
        let value: Vec<String> = keyword.types().map(|subtag| subtag.to_string()).collect();
        if value.is_empty() { String::from("true") } else { value.join("-") }
    }))
}

fn main() -> Result<(), Box<dyn Error>> {
    let calendar: Key = "ca".parse()?;
    let tag = "th-TH-u-ca-buddhist-kn".parse()?;
    assert_eq!(setting(&tag, calendar)?.as_deref(), Some("buddhist"));
    assert_eq!(setting(&tag, "kn".parse()?)?.as_deref(), Some("true"));
    assert_eq!(setting(&tag, "co".parse()?)?, None);

    let hijri = "ar-SA-u-ca-islamic-umalqura".parse()?;
    assert_eq!(setting(&hijri, calendar)?.as_deref(), Some("islamic-umalqura"));

    let private = "en-x-u-ca-roc".parse()?;
    assert_eq!(setting(&private, calendar)?, None);

    // The tag is well-formed, but a key ends with a letter.
    let broken = "en-u-c1-abc".parse()?;
    assert!(setting(&broken, calendar).is_err());
    Ok(())
}
