//! How do I use a registry that is newer than the one in the crate?
//!
//! IANA updates the registry several times a year. If you can't wait for the next release of `endonym`, download the [registry](https://www.iana.org/assignments/language-subtag-registry/language-subtag-registry), and load it with `OwnedRegistry::from_text`. Every function that takes a registry takes this one too.
//!
//! Check that the download is complete. A file that is cut off can still load, and then the rest is missing.
//!
//! Also compare the dates before you use the file. After an update of the crate, the registry in it can be newer than your copy.

use endonym::{
    registry::{BundledRegistry, LoadError, OwnedRegistry, SubtagRegistry, validate},
    tag::LanguageTag,
};
use std::error::Error;

/// A registry with a single language, which doesn't exist. The real one has more than 9,000 records.
const DOWNLOADED: &str = "\
File-Date: 2099-01-01
%%
Type: language
Subtag: zzy
Description: Invented for this example
Added: 2099-01-01
";

/// The registry in `text` if it is newer than the one in the crate, and else the one in the crate.
fn newest(text: &str) -> Result<Box<dyn SubtagRegistry>, LoadError> {
    let loaded = OwnedRegistry::from_text(text)?;
    Ok(if loaded.file_date() > BundledRegistry.file_date() {
        Box::new(loaded)
    } else {
        Box::new(BundledRegistry)
    })
}

fn main() -> Result<(), Box<dyn Error>> {
    let tag: LanguageTag = "zzy".parse()?;
    assert!(validate(&BundledRegistry, &tag).is_err());

    let registry = newest(DOWNLOADED)?;
    assert_eq!(registry.file_date().to_string(), "2099-01-01");
    assert!(validate(&*registry, &tag).is_ok());

    let old = newest(&DOWNLOADED.replace("2099", "2020"))?;
    assert_eq!(old.file_date(), BundledRegistry.file_date());

    // A record without its required fields is an error.
    let error = newest("File-Date: 2099-01-01\n%%\nType: language\n").err().ok_or("it loaded")?;
    println!("{error}");
    Ok(())
}
