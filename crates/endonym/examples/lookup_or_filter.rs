//! How do I find the best translation for a reader, or everything in their language?
//!
//! `lookup` returns one tag, for example for a page that has several translations. `filter_basic` returns every tag that matches, for example for a list of videos.
//!
//! Don't use one in place of the other. `lookup` only drops parts of a range, so a reader who wants `en` doesn't get a page in `en-GB`. Filtering finds the tags that start with the range, so a reader who wants `en-AU` doesn't get a page in `en`.

use endonym::{
    range::{BasicRange, LookupTrim, filter_basic, lookup},
    tag::{LanguageTag, ParseError},
};
use std::error::Error;

/// The translation for a reader with these languages, the best one first, or the default if there is none.
fn translation<'a>(languages: &[BasicRange], available: &'a [LanguageTag], default: &'a LanguageTag) -> &'a LanguageTag {
    lookup(languages, available, LookupTrim::DropExtensionsAndPrivateUse).unwrap_or(default)
}

fn main() -> Result<(), Box<dyn Error>> {
    let tags = |texts: &[&str]| texts.iter().map(|text| text.parse()).collect::<Result<Vec<LanguageTag>, ParseError>>();

    let pages = tags(&["en", "de", "de-CH"])?;
    let default = "en".parse()?;
    assert_eq!(translation(&["de-AT".parse()?], &pages, &default), "de");
    assert_eq!(translation(&["fr-CH".parse()?, "de-CH".parse()?], &pages, &default), "de-CH");
    assert_eq!(translation(&["sl".parse()?], &pages, &default), "en");

    let videos = tags(&["en-GB", "de-AT", "en-US", "fr"])?;
    let english: [BasicRange; 1] = ["en".parse()?];
    let found: Vec<&LanguageTag> = filter_basic(&english, &videos).collect();
    assert_eq!(found, ["en-GB", "en-US"]);

    // Each function finds nothing for the other task.
    assert_eq!(lookup(&english, &videos, LookupTrim::KeepAll), None);
    let australian: [BasicRange; 1] = ["en-AU".parse()?];
    assert_eq!(filter_basic(&australian, &pages).count(), 0);
    Ok(())
}
