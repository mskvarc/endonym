//! The case-insensitive key that tags compare, order and hash by.

use core::{
    cmp::Ordering,
    fmt,
    hash::{Hash, Hasher},
    ptr,
};

/// How many bytes of text one hashed word holds.
const WORD: usize = 8;

/// A view of a text as the key a language tag compares, orders and hashes by. The key reads ASCII letters regardless of case, since RFC 5646 section 2.1.1 makes tags equal regardless of case.
///
/// Every [`LanguageTag`](crate::tag::LanguageTag) borrows as a `TagKey`, so a map keyed by tags finds one from a text without parsing it or allocating. Any text makes a key; it need not be a well-formed tag.
///
/// ```
/// use endonym::tag::{LanguageTag, TagKey};
/// use std::collections::HashMap;
///
/// let mut names = HashMap::new();
/// names.insert("en-GB".parse::<LanguageTag>()?, "British English");
/// assert_eq!(names.get(TagKey::new("EN-gb")), Some(&"British English"));
/// assert_eq!(TagKey::new("sr-Latn"), TagKey::new("SR-LATN"));
/// # Ok::<(), anyhow::Error>(())
/// ```
#[repr(transparent)]
pub struct TagKey(str);

impl TagKey {
    /// The key of `text`.
    #[must_use]
    #[expect(unsafe_code, reason = "a `&str` becomes a `&TagKey` only through a pointer cast")]
    pub const fn new(text: &str) -> &TagKey {
        // Sound, because `TagKey` is `repr(transparent)` over `str`, so both have one layout and the same pointer metadata, and the reference keeps the lifetime of `text`.
        unsafe { &*(ptr::from_ref(text) as *const TagKey) }
    }

    /// The text as given.
    #[must_use]
    pub const fn as_str(&self) -> &str {
        &self.0
    }

    /// The bytes of the text with ASCII letters in lowercase.
    fn folded_bytes(&self) -> impl Iterator<Item = u8> + '_ {
        self.0.bytes().map(|byte| byte.to_ascii_lowercase())
    }
}

// Shows the text alone, as `str` shows it, where a derive would wrap it in the type's name.
impl fmt::Debug for TagKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, formatter)
    }
}

impl fmt::Display for TagKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, formatter)
    }
}

// Equality, ordering and hashing fold ASCII case, which the derives of `str` do not.
impl PartialEq for TagKey {
    fn eq(&self, other: &TagKey) -> bool {
        self.0.eq_ignore_ascii_case(&other.0)
    }
}

impl Eq for TagKey {}

impl PartialOrd for TagKey {
    fn partial_cmp(&self, other: &TagKey) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for TagKey {
    fn cmp(&self, other: &TagKey) -> Ordering {
        self.folded_bytes().cmp(other.folded_bytes())
    }
}

impl Hash for TagKey {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_usize(self.0.len());
        for chunk in self.0.as_bytes().chunks(WORD) {
            let mut word = [0; WORD];
            word.iter_mut().zip(chunk).for_each(|(folded, byte)| *folded = byte.to_ascii_lowercase());
            state.write_u64(u64::from_le_bytes(word));
        }
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use crate::tag::TagKey;
    use core::{cmp::Ordering, hash::BuildHasher, ptr};
    use std::{hash::RandomState, string::String};

    #[test]
    fn keys_that_differ_only_in_case_are_equal_and_hash_equal() {
        let state = RandomState::new();
        let keys = [TagKey::new("mn-Cyrl-MN"), TagKey::new("MN-cYRL-mn"), TagKey::new("mN-cYrL-Mn")];
        for key in keys {
            assert_eq!(key, keys[0]);
            assert_eq!(key.cmp(keys[0]), Ordering::Equal);
            assert_eq!(state.hash_one(key), state.hash_one(keys[0]));
        }
    }

    #[test]
    fn keys_order_as_their_lowercase_text() {
        assert!(TagKey::new("EN") < TagKey::new("en-GB"));
        assert!(TagKey::new("de-CH") < TagKey::new("DE-de"));
        assert!(TagKey::new("Zh") > TagKey::new("yue"));
    }

    #[test]
    fn keys_of_different_texts_differ() {
        let state = RandomState::new();
        assert_ne!(TagKey::new("en"), TagKey::new("en-US"));
        assert_ne!(TagKey::new("de-AT"), TagKey::new("de-CH"));
        assert_ne!(state.hash_one(TagKey::new("abcdefgh")), state.hash_one(TagKey::new("abcdefgh-")));
    }

    #[test]
    fn a_key_views_its_text_without_a_copy() {
        let text = String::from("zh-Hant-TW");
        assert!(ptr::eq(TagKey::new(&text).as_str(), text.as_str()));
        assert_eq!(TagKey::new("").as_str(), "");
    }

    #[test]
    fn a_key_shows_its_text_as_given() {
        assert_eq!(TagKey::new("EN-gb").as_str(), "EN-gb");
        assert_eq!(std::format!("{} {:?}", TagKey::new("EN-gb"), TagKey::new("EN-gb")), "EN-gb \"EN-gb\"");
    }
}
