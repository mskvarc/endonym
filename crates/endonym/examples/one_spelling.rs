//! How do I store tags so that old and new codes have the same spelling?
//!
//! You need this when you group or count by language, or compare tags in a database. Store the canonical form, which writes `iw` and `he`, the old and the new code of Hebrew, in the same way.
//!
//! Lower case isn't enough for that. It makes `EN-gb` and `en-GB` the same, but `iw` and `he` stay different. Keep the original text too if you may need it later, because a newer registry can give a tag another canonical form.

use endonym::{
    registry::{BundledRegistry, canonical_form},
    tag::LanguageTag,
};
use std::{collections::BTreeMap, error::Error};

/// The tags of some books, as different libraries write them.
const BOOKS: [&str; 6] = ["he", "iw", "HE", "zh-yue", "yue", "i-klingon"];

/// How many of these books there are in each language.
fn count(tags: &[&str]) -> Result<BTreeMap<LanguageTag, usize>, Box<dyn Error>> {
    let mut counts = BTreeMap::new();
    for text in tags {
        let tag = canonical_form(&BundledRegistry, &LanguageTag::try_from(*text)?)?;
        *counts.entry(tag).or_default() += 1;
    }
    Ok(counts)
}

fn main() -> Result<(), Box<dyn Error>> {
    let counts = count(&BOOKS)?;
    let expected = [("he".parse()?, 3), ("tlh".parse()?, 1), ("yue".parse()?, 2)];
    assert_eq!(counts, BTreeMap::from(expected));

    // `==` ignores the case, and nothing else.
    let old: LanguageTag = "iw".parse()?;
    assert!(old == "IW" && old != "he");

    // The canonical form keeps a script that isn't needed.
    assert_eq!(canonical_form(&BundledRegistry, &"en-latn-us".parse::<LanguageTag>()?)?.as_str(), "en-Latn-US");
    Ok(())
}
