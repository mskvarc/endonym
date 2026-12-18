//! Tags compare regardless of case (RFC 5646 section 2.1.1), across storages, and as map keys found by text.

use endonym::tag::{LanguageTag, Rejected, TagKey};
use indexmap::IndexMap;
use std::{
    cmp::Ordering,
    collections::{BTreeMap, HashMap},
    hash::{BuildHasher, RandomState},
};

#[test]
fn tags_that_differ_only_in_case_are_equal_hash_equal_and_order_equal() -> anyhow::Result<()> {
    let state = RandomState::new();
    let tags: [LanguageTag; 3] = ["mn-Cyrl-MN".parse()?, "MN-cYRL-mn".parse()?, "mN-cYrL-Mn".parse()?];
    for tag in &tags {
        assert_eq!(tag, &tags[0]);
        assert_eq!(tag.cmp(&tags[0]), Ordering::Equal);
        assert_eq!(state.hash_one(tag), state.hash_one(&tags[0]));
    }
    Ok(())
}

/// The canonical case of RFC 5646 section 2.1.1 puts language subtags in lowercase, scripts in titlecase, regions in uppercase, and every other subtag in lowercase.
#[test]
fn the_examples_of_rfc_5646_section_2_1_1_take_their_canonical_case() -> anyhow::Result<()> {
    for (text, canonical) in [
        ("mn-cyrl-mn", "mn-Cyrl-MN"),
        ("en-ca-x-ca", "en-CA-x-ca"),
        ("SGN-be-fr", "sgn-BE-FR"),
        ("az-latn-x-latn", "az-Latn-x-latn"),
        ("EN-A-BBB-X-PRIV", "en-a-bbb-x-priv"),
        ("I-KLINGON", "i-klingon"),
    ] {
        let tag = LanguageTag::parse(text)?;
        assert_eq!(tag.canonical_case().to_string(), canonical, "{text}");
        assert_eq!(tag.to_canonical_case().as_str(), canonical, "{text}");
    }
    Ok(())
}

#[test]
fn maps_keyed_by_tags_find_a_tag_by_its_text_in_any_case() -> anyhow::Result<()> {
    let tag: LanguageTag = "en-GB".parse()?;
    let key = TagKey::new("EN-gb");
    let hash_map = HashMap::from([(tag.clone(), 1)]);
    let btree_map = BTreeMap::from([(tag.clone(), 2)]);
    let index_map = IndexMap::<LanguageTag, i32>::from([(tag, 3)]);
    assert_eq!(hash_map.get(key), Some(&1));
    assert_eq!(btree_map.get(key), Some(&2));
    assert_eq!(index_map.get(key), Some(&3));
    Ok(())
}

#[test]
fn a_tag_equals_its_other_case_in_every_storage() -> anyhow::Result<()> {
    let borrowed = LanguageTag::parse("fr-CH")?;
    let owned: LanguageTag = "fr-CH".parse()?;
    let string = LanguageTag::parse(String::from("fr-CH"))?;
    assert_eq!(borrowed, LanguageTag::parse("FR-ch")?);
    assert_eq!(owned, "FR-ch".parse::<LanguageTag>()?);
    assert_eq!(string, LanguageTag::parse(String::from("FR-ch"))?);
    assert_eq!(borrowed, "FR-ch");
    Ok(())
}

/// The sizes count pointers, so they hold on 64-bit targets.
#[cfg(target_pointer_width = "64")]
#[test]
fn an_owned_tag_takes_40_bytes_and_a_borrowed_one_32() {
    assert_eq!(size_of::<LanguageTag>(), 40);
    assert_eq!(size_of::<LanguageTag<&str>>(), 32);
}

#[test]
fn a_refused_string_is_returned_to_the_caller() {
    let rejected = LanguageTag::parse(String::from("en_US")).err();
    assert_eq!(rejected.map(Rejected::into_input), Some(String::from("en_US")));
}
