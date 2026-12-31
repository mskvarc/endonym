//! How do I read language tags from JSON?
//!
//! With the `serde` feature, a field or the key of a map can be a `LanguageTag`. The tag is checked while it is read, and it is written again exactly as it was.
//!
//! `LanguageTag<&str>` borrows from the input, so it saves a copy. But it only works for a string without escapes, and a program may write `-` as `\u002d`. Use it for input that you wrote yourself, and the plain `LanguageTag` for everything else. That one doesn't allocate either if the tag has at most 23 bytes.

use endonym::tag::{LanguageTag, TagKey};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, error::Error};

/// A product with its name in several languages.
#[derive(Deserialize, Serialize)]
struct Product {
    /// The language of the reviews.
    reviews: LanguageTag,
    /// The name in each language.
    name: BTreeMap<LanguageTag, String>,
}

fn main() -> Result<(), Box<dyn Error>> {
    let json = r#"{"reviews":"EN-gb","name":{"de":"Lampe","en":"Lamp"}}"#;
    let product: Product = serde_json::from_str(json)?;
    assert_eq!(product.reviews, "en-GB");
    assert_eq!(product.name.get(TagKey::new("DE")).map(String::as_str), Some("Lampe"));
    assert_eq!(serde_json::to_string(&product)?, json);

    let error = serde_json::from_str::<LanguageTag>(r#""en_GB""#).err().ok_or("it is a tag")?;
    assert_eq!(error.to_string(), r#"invalid language tag "en_GB": invalid character '_' at byte 2"#);

    let escaped = r#""en\u002dGB""#;
    assert_eq!(serde_json::from_str::<LanguageTag>(escaped)?, "en-GB");
    assert!(serde_json::from_str::<LanguageTag<&str>>(escaped).is_err());
    Ok(())
}
