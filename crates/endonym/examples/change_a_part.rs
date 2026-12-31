//! How do I change the region of a tag and keep everything else?
//!
//! Read the parts with `as_normal`, and pass them to `TagParts` with the new region. This also works when the tag had no region, because every part goes to its place. The new tag has the usual case, and its extensions are in alphabetical order.
//!
//! Don't replace the region in the text. In `de-DE`, the language has the same letters, and in other tags the region is missing.

use endonym::{
    build::{BuildError, ExtensionParts, TagParts},
    subtag::Region,
    tag::LanguageTag,
};
use std::error::Error;

/// `tag` with another region, or `None` if a tag of its kind has no region. Those are private tags such as `x-shop`, and old ones such as `i-klingon`.
fn with_region(tag: &LanguageTag, region: Region) -> Result<Option<LanguageTag>, BuildError> {
    // A tag with a second extended language isn't valid, and `TagParts` only takes one.
    tag.check_structure()?;
    let Some(normal) = tag.as_normal() else {
        return Ok(None);
    };
    let extensions = normal
        .extensions()
        .map(|extension| ExtensionParts::new(extension.singleton(), extension.subtags()));
    let private_use = normal.private_use().into_iter().flat_map(|section| section.subtags());
    TagParts::new(normal.language())
        .maybe_extlang(normal.extlangs().next())
        .maybe_script(normal.script())
        .region(region)
        .variants(normal.variants())
        .extensions(extensions)
        .private_use(private_use)
        .to_tag()
        .map(Some)
}

fn main() -> Result<(), Box<dyn Error>> {
    let austria: Region = "AT".parse()?;
    for (tag, expected) in [
        ("de-DE", "de-AT"),
        ("de", "de-AT"),
        ("de-Latn-1996", "de-Latn-AT-1996"),
        ("de-DE-u-co-phonebk-x-shop", "de-AT-u-co-phonebk-x-shop"),
    ] {
        let changed = with_region(&tag.parse()?, austria)?;
        assert_eq!(changed.as_ref().map(LanguageTag::as_str), Some(expected));
    }
    assert_eq!(with_region(&"i-klingon".parse()?, austria)?, None);

    // In the text, the language changes too.
    assert_eq!("de-de".replace("de", "AT"), "AT-AT");
    Ok(())
}
