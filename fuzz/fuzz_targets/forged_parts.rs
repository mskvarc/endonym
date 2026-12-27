//! Builds tags and ranges from arbitrary parts through the hidden constructors the macros' expansions call, as a forged expansion would. Whatever the text, the kind, the component ends and the uniqueness, every accessor, iterator, comparison, conversion and match runs without a panic.
#![no_main]

use endonym::{
    range::{BasicRange, ExtendedRange, LookupTrim, filter_basic, filter_extended, lookup},
    registry::{BundledRegistry, advise, canonical_form, extlang_form, validate},
    tag::{Grandfathered, LanguageTag, SubtagUniqueness, TagKey, TagKind},
};
use libfuzzer_sys::fuzz_target;
use std::{
    hash::{BuildHasher, RandomState},
    hint::black_box,
};

fuzz_target!(|parts: (&str, &str, u8, [u16; 6], bool)| {
    let (text, other, kind, ends, duplicated) = parts;
    let tag = LanguageTag::from_macro(text, forged_kind(kind), forged_ends(text, ends), forged_uniqueness(duplicated));
    let other = LanguageTag::parse(other).ok();
    read_tag(&tag);
    consult_registry(&tag);
    compare(&tag, other.as_ref());
    match_ranges(text, &tag, other.as_ref());
});

/// Runs every registry function on a forged tag. None panics, whatever the layout claims.
fn consult_registry(tag: &LanguageTag<&str>) {
    black_box((
        validate(&BundledRegistry, tag).err(),
        advise(&BundledRegistry, tag).ok(),
        canonical_form(&BundledRegistry, tag).err(),
        extlang_form(&BundledRegistry, tag).err(),
    ));
}

/// The tag kind `choice` picks among normal, private use and the grandfathered tags.
fn forged_kind(choice: u8) -> TagKind {
    match choice % 3 {
        0 => TagKind::Normal,
        1 => TagKind::PrivateUse,
        _ => Grandfathered::ALL
            .get(usize::from(choice / 3) % Grandfathered::ALL.len())
            .copied()
            .map_or(TagKind::Normal, TagKind::Grandfathered),
    }
}

/// Component ends no further than one byte past the end of `text`, in any order, some inside a character.
fn forged_ends(text: &str, ends: [u16; 6]) -> [u16; 6] {
    let bound = text.len() + 2;
    ends.map(|end| u16::try_from(usize::from(end) % bound).unwrap_or(end))
}

/// The uniqueness `duplicated` names.
const fn forged_uniqueness(duplicated: bool) -> SubtagUniqueness {
    if duplicated { SubtagUniqueness::Duplicated } else { SubtagUniqueness::Unique }
}

/// Every accessor and iterator of `tag`, its normal view, its extensions and its case forms.
fn read_tag(tag: &LanguageTag<&str>) {
    black_box((tag.kind(), tag.uniqueness(), tag.as_grandfathered(), tag.language(), tag.script(), tag.region()));
    black_box((
        tag.check_structure().err(),
        tag.to_string(),
        format!("{tag:?}"),
        tag.as_borrowed(),
        tag.to_owned_tag(),
        tag.into_storage::<String>(),
    ));
    let canonical = tag.canonical_case().to_string();
    black_box((canonical, tag.to_canonical_case().to_canonical_case()));
    if let Some(private_use) = tag.private_use() {
        black_box((private_use.as_str(), private_use.subtags().len(), private_use.subtags().rev().count()));
    }
    let Some(normal) = tag.as_normal() else {
        return;
    };
    black_box((normal.language(), normal.script(), normal.region()));
    black_box((
        normal.extlangs().len(),
        normal.extlangs().rev().count(),
        normal.variants().len(),
        normal.variants().rev().count(),
    ));
    for extension in normal.extensions() {
        black_box((extension.as_str(), extension.subtags().len(), extension.subtags().rev().count()));
        black_box(normal.extension(extension.singleton()));
    }
    if let Some(private_use) = normal.private_use() {
        black_box(private_use.subtags().count());
    }
    if let Ok(Some(unicode)) = tag.unicode_extension() {
        black_box(unicode.attributes().count());
        for keyword in unicode.keywords() {
            black_box((keyword.types().count(), unicode.keyword(keyword.key())));
        }
    }
    if let Ok(Some(transformed)) = tag.transformed_extension() {
        if let Some(source) = transformed.source() {
            black_box((source.as_str(), source.language(), source.script(), source.region(), source.variants().count()));
        }
        for field in transformed.fields() {
            black_box((field.separator(), field.subtags().count()));
        }
    }
}

/// `tag` compared, ordered and hashed against itself, its key and a parsed tag.
fn compare(tag: &LanguageTag<&str>, other: Option<&LanguageTag<&str>>) {
    let state = RandomState::new();
    assert_eq!(tag, black_box(tag));
    assert_eq!(state.hash_one(tag), state.hash_one(TagKey::new(tag.as_str())));
    if let Some(other) = other {
        black_box((tag == other, tag.cmp(other), tag.partial_cmp(other)));
    }
}

/// `text` as a forged basic and extended range, and `tag` as the ranges it converts to, matched, filtered and looked up against `tag` and a parsed tag.
fn match_ranges(text: &str, tag: &LanguageTag<&str>, other: Option<&LanguageTag<&str>>) {
    let basic = BasicRange::from_macro(text);
    let extended = ExtendedRange::from_macro(text);
    let tags: Vec<LanguageTag<&str>> = [Some(*tag), other.copied()].into_iter().flatten().collect();
    for target in &tags {
        black_box((basic.matches(target), extended.matches(target)));
        black_box((BasicRange::from(*target).matches(tag), ExtendedRange::from(*target).matches(tag)));
    }
    black_box((basic.is_wildcard(), basic == extended.as_str(), basic.to_string()));
    black_box((basic.into_storage::<String>(), extended.into_storage::<String>()));
    for trim in [LookupTrim::KeepAll, LookupTrim::DropExtensionsAndPrivateUse] {
        black_box(basic.lookup_candidates(trim).count());
        black_box(lookup([&basic], &tags, trim));
    }
    black_box((filter_basic([&basic], &tags).count(), filter_extended([&extended], &tags).count()));
}
