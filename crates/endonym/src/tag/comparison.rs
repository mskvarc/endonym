//! Equality, ordering and hashing of language tags and ranges by their [`TagKey`], across storages and with text.

use crate::tag::{LanguageTag, TagKey};
use core::borrow::Borrow;

/// Implements equality, ordering and hashing for the text type `$type<S>`, which has an `as_str` method, through the [`TagKey`] of its text, across storages and with `str` and `&str` in both directions. It implements `AsRef<str>` too.
///
/// The storage compares its text case-sensitively, and RFC 5646 section 2.1.1 and RFC 4647 section 2 make tags and ranges that differ only in case equal; no derive compares through a projection of the fields. The text alone decides, since a tag's layout follows from its text.
macro_rules! compare_through_key {
    ($type:ident) => {
        impl<S: AsRef<str>, T: AsRef<str>> PartialEq<$type<T>> for $type<S> {
            fn eq(&self, other: &$type<T>) -> bool {
                $crate::tag::TagKey::new(self.as_str()) == $crate::tag::TagKey::new(other.as_str())
            }
        }

        impl<S: AsRef<str>> Eq for $type<S> {}

        impl<S: AsRef<str>> PartialEq<str> for $type<S> {
            fn eq(&self, other: &str) -> bool {
                $crate::tag::TagKey::new(self.as_str()) == $crate::tag::TagKey::new(other)
            }
        }

        impl<S: AsRef<str>> PartialEq<&str> for $type<S> {
            fn eq(&self, other: &&str) -> bool {
                $crate::tag::TagKey::new(self.as_str()) == $crate::tag::TagKey::new(other)
            }
        }

        impl<S: AsRef<str>> PartialEq<$type<S>> for str {
            fn eq(&self, other: &$type<S>) -> bool {
                $crate::tag::TagKey::new(self) == $crate::tag::TagKey::new(other.as_str())
            }
        }

        impl<S: AsRef<str>> PartialEq<$type<S>> for &str {
            fn eq(&self, other: &$type<S>) -> bool {
                $crate::tag::TagKey::new(self) == $crate::tag::TagKey::new(other.as_str())
            }
        }

        impl<S: AsRef<str>> AsRef<str> for $type<S> {
            fn as_ref(&self) -> &str {
                self.as_str()
            }
        }

        impl<S: AsRef<str>, T: AsRef<str>> PartialOrd<$type<T>> for $type<S> {
            fn partial_cmp(&self, other: &$type<T>) -> Option<::core::cmp::Ordering> {
                Some($crate::tag::TagKey::new(self.as_str()).cmp($crate::tag::TagKey::new(other.as_str())))
            }
        }

        impl<S: AsRef<str>> Ord for $type<S> {
            fn cmp(&self, other: &$type<S>) -> ::core::cmp::Ordering {
                $crate::tag::TagKey::new(self.as_str()).cmp($crate::tag::TagKey::new(other.as_str()))
            }
        }

        impl<S: AsRef<str>> ::core::hash::Hash for $type<S> {
            fn hash<H: ::core::hash::Hasher>(&self, state: &mut H) {
                $crate::tag::TagKey::new(self.as_str()).hash(state);
            }
        }
    };
}

pub(crate) use compare_through_key;

compare_through_key!(LanguageTag);

// A map keyed by tags finds one from its text, because the key equals, orders and hashes as the tag does.
impl<S: AsRef<str>> Borrow<TagKey> for LanguageTag<S> {
    fn borrow(&self) -> &TagKey {
        TagKey::new(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use crate::tag::{LanguageTag, ParseError, TagKey, TagText};
    use core::{borrow::Borrow, cmp::Ordering, hash::BuildHasher};
    use std::{hash::RandomState, string::String};

    #[test]
    fn tags_that_differ_only_in_case_are_equal_across_storages() -> Result<(), ParseError> {
        let borrowed = LanguageTag::<&str>::try_from("fr-CH")?;
        let owned: LanguageTag = "FR-ch".parse()?;
        let string = LanguageTag::parse(String::from("Fr-Ch")).map_err(|rejected| rejected.error())?;
        assert_eq!(borrowed, owned);
        assert_eq!(owned, string);
        assert_eq!(string, borrowed);
        assert_eq!(borrowed.partial_cmp(&string), Some(Ordering::Equal));
        Ok(())
    }

    #[test]
    fn a_tag_equals_its_text_in_any_case() -> Result<(), ParseError> {
        let tag: LanguageTag = "en-GB".parse()?;
        assert_eq!(tag, "EN-gb");
        assert_eq!(tag, *"en-gb");
        assert_ne!(tag, "en-US");
        Ok(())
    }

    #[test]
    fn a_tag_hashes_and_orders_as_its_key() -> Result<(), ParseError> {
        let state = RandomState::new();
        let tag: LanguageTag<TagText> = "mn-Cyrl-MN".parse()?;
        let key: &TagKey = tag.borrow();
        assert_eq!(state.hash_one(&tag), state.hash_one(key));
        assert_eq!(state.hash_one(&tag), state.hash_one(TagKey::new("MN-cYRL-mn")));
        assert!(tag < "mn-Latn".parse::<LanguageTag>()?);
        Ok(())
    }
}
