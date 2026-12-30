//! Parses any text as a language tag and runs every accessor and iterator of an accepted one. It checks that nothing panics, that the typed components spell the text back regardless of case, that comparison, canonical case and the structure check agree with the parse, that the `-u-` and `-t-` extensions read back as written or break at one of their subtags, and that the tag built from the parts of its layout, as the expansion of `tag!` builds it, reads as the parsed one. The text is also read as the subtags of a `-u-` and a `-t-` extension.
#![no_main]

use endonym::{
    extension::{FieldSeparator, Key, TransformedExtension, UnicodeExtension},
    subtag::{ExtensionSubtag, Extlang, Language, PrivateUseSubtag, Region, Script, Singleton, Variant},
    tag::{LanguageTag, NormalTag, ParseError, PrivateUse, StructureError, TagKey, TagKind},
};
use endonym_grammar::tag::{Layout, SubtagUniqueness, parse_language_tag};
use libfuzzer_sys::fuzz_target;
use std::{
    cmp::Ordering,
    fmt::{self, Display, Write},
    hash::{BuildHasher, RandomState},
    str::FromStr,
};

fuzz_target!(|text: &str| {
    let singletons = ExtensionSingletons::parse();
    assert!(singletons.is_ok(), "{singletons:?}");
    let Ok(singletons) = singletons else {
        return;
    };
    if let Ok(tag) = LanguageTag::parse(text) {
        check_spelling(&tag);
        check_comparison(&tag);
        check_canonical_case(&tag);
        check_structure(&tag);
        check_extensions(&tag, singletons);
        check_rebuilt(&tag);
    }
    check_extension_text(text, singletons);
    check_value::<Language>(text);
    check_value::<Extlang>(text);
    check_value::<Script>(text);
    check_value::<Region>(text);
    check_value::<Variant>(text);
    check_value::<Singleton>(text);
    check_value::<ExtensionSubtag>(text);
    check_value::<PrivateUseSubtag>(text);
    check_value::<Key>(text);
    check_value::<FieldSeparator>(text);
});

/// The singletons that start the `-u-` and `-t-` extensions, parsed once for each input.
#[derive(Debug, Clone, Copy)]
struct ExtensionSingletons {
    /// `u`, the Unicode locale extension of RFC 6067.
    unicode: Singleton,
    /// `t`, the transformed content extension of RFC 6497.
    transformed: Singleton,
}

impl ExtensionSingletons {
    /// `u` and `t` read as singletons.
    fn parse() -> Result<ExtensionSingletons, ParseError> {
        Ok(ExtensionSingletons {
            unicode: "u".parse()?,
            transformed: "t".parse()?,
        })
    }
}

/// `spelled`, written out from typed components, is `text` in some case; `None` when there was nothing to write it from or writing it failed.
fn assert_spells(spelled: Option<&str>, text: &str) {
    assert!(
        spelled.is_some_and(|spelled| spelled.eq_ignore_ascii_case(text)),
        "{text:?} spelled {spelled:?}"
    );
}

/// The components of the tag, read through every accessor and iterator, spell its text in some case.
fn check_spelling(tag: &LanguageTag<&str>) {
    let text = tag.as_str();
    let spelled = match tag.kind() {
        TagKind::Normal => tag.as_normal().and_then(|normal| {
            assert_eq!(tag.language(), Some(normal.language()), "{text:?}");
            assert_eq!((tag.script(), tag.region()), (normal.script(), normal.region()), "{text:?}");
            normal_spelling(&normal).ok()
        }),
        TagKind::PrivateUse => {
            assert!(tag.as_normal().is_none() && tag.language().is_none(), "{text:?}");
            tag.private_use().and_then(|private_use| {
                assert_eq!(private_use.as_str(), text);
                private_use_spelling(&private_use).ok()
            })
        }
        TagKind::Grandfathered(grandfathered) => {
            assert!(tag.as_normal().is_none() && tag.private_use().is_none(), "{text:?}");
            assert_eq!(tag.as_grandfathered(), Some(grandfathered));
            Some(grandfathered.as_str().to_owned())
        }
    };
    assert_spells(spelled.as_deref(), text);
}

/// A normal tag spelled from its typed components, and its iterators checked against each other.
fn normal_spelling(normal: &NormalTag<'_>) -> Result<String, fmt::Error> {
    let mut spelled = normal.language().to_string();
    let extlangs = normal.extlangs();
    assert!(extlangs.len() <= 3);
    for extlang in extlangs {
        write!(spelled, "-{extlang}")?;
    }
    if let Some(script) = normal.script() {
        write!(spelled, "-{script}")?;
    }
    if let Some(region) = normal.region() {
        write!(spelled, "-{region}")?;
    }
    let variants: Vec<Variant> = normal.variants().collect();
    assert_eq!(normal.variants().len(), variants.len());
    assert!(normal.variants().rev().eq(variants.iter().rev().copied()));
    for variant in &variants {
        write!(spelled, "-{variant}")?;
    }
    for extension in normal.extensions() {
        let first = normal.extension(extension.singleton()).map(|first| first.as_str());
        let expected = normal
            .extensions()
            .find(|other| other.singleton() == extension.singleton())
            .map(|other| other.as_str());
        assert_eq!(first, expected);
        let mut extension_spelled = extension.singleton().to_string();
        assert!(extension.subtags().len() >= 1);
        for subtag in extension.subtags() {
            write!(extension_spelled, "-{subtag}")?;
        }
        assert_spells(Some(&extension_spelled), extension.as_str());
        write!(spelled, "-{extension_spelled}")?;
    }
    if let Some(private_use) = normal.private_use() {
        write!(spelled, "-{}", private_use_spelling(&private_use)?)?;
    }
    Ok(spelled)
}

/// A private use section spelled from its typed subtags.
fn private_use_spelling(private_use: &PrivateUse<'_>) -> Result<String, fmt::Error> {
    assert!(private_use.subtags().len() >= 1);
    let mut spelled = String::from("x");
    for subtag in private_use.subtags() {
        write!(spelled, "-{subtag}")?;
    }
    Ok(spelled)
}

/// The tag equals, hashes and orders as the same text in other case and other storage, and as its key.
fn check_comparison(tag: &LanguageTag<&str>) {
    let state = RandomState::new();
    let upper = tag.as_str().to_ascii_uppercase();
    let upper_tag = LanguageTag::parse(upper.as_str());
    assert!(upper_tag.is_ok(), "{upper:?}: {upper_tag:?}");
    let Ok(upper_tag) = upper_tag else {
        return;
    };
    let owned = tag.to_owned_tag();
    assert_eq!(*tag, upper_tag);
    assert_eq!(*tag, owned);
    assert_eq!(tag.cmp(&upper_tag), Ordering::Equal);
    assert_eq!(state.hash_one(tag), state.hash_one(upper_tag));
    assert_eq!(state.hash_one(tag), state.hash_one(TagKey::new(&upper)));
    assert_eq!((upper_tag.kind(), upper_tag.check_structure()), (tag.kind(), tag.check_structure()));
    assert_eq!(tag.to_string(), tag.as_str());
}

/// The canonical case keeps the text but its case, and is idempotent.
fn check_canonical_case(tag: &LanguageTag<&str>) {
    let canonical = tag.canonical_case().to_string();
    assert!(canonical.eq_ignore_ascii_case(tag.as_str()), "{:?} canonical {canonical:?}", tag.as_str());
    let owned = tag.to_canonical_case();
    assert_eq!(owned.as_str(), canonical);
    assert_eq!(owned.to_canonical_case().as_str(), canonical);
}

/// The structure check reports a repeat exactly when the parse found one, unless a reserved extended language subtag comes first.
fn check_structure(tag: &LanguageTag<&str>) {
    let reserved_extlang = tag.as_normal().is_some_and(|normal| normal.extlangs().len() > 1);
    let layout = parse_language_tag(tag.as_str());
    assert!(layout.is_ok(), "{:?}: {layout:?}", tag.as_str());
    let Ok(layout) = layout else {
        return;
    };
    let (structure, uniqueness) = (tag.check_structure(), layout.uniqueness());
    let agrees = match (structure, uniqueness) {
        (Err(StructureError::ReservedExtlang { .. }), _) => reserved_extlang,
        (Ok(()), SubtagUniqueness::Unique)
        | (Err(StructureError::DuplicateVariant { .. } | StructureError::DuplicateSingleton { .. }), SubtagUniqueness::Duplicated) => !reserved_extlang,
        (Ok(()), SubtagUniqueness::Duplicated)
        | (Err(StructureError::DuplicateVariant { .. } | StructureError::DuplicateSingleton { .. }), SubtagUniqueness::Unique)
        | (Err(_), _) => false,
    };
    assert!(agrees, "{:?}: {structure:?} with {uniqueness:?}", tag.as_str());
}

/// The `-u-` and `-t-` extensions of the tag read back as the first extension with their singleton, or break at a subtag of it; the normal view reads the same.
fn check_extensions(tag: &LanguageTag<&str>, singletons: ExtensionSingletons) {
    let text = tag.as_str();
    let normal = tag.as_normal();
    let first = |singleton: Singleton| normal.and_then(|normal| normal.extension(singleton)).map(|extension| extension.as_str());
    let unicode = tag.unicode_extension();
    let from_view = normal.map_or(Ok(None), |normal| normal.unicode_extension());
    assert_eq!(
        unicode.map(|unicode| unicode.map(|unicode| unicode.as_str())),
        from_view.map(|unicode| unicode.map(|unicode| unicode.as_str()))
    );
    match unicode {
        Ok(Some(unicode)) => {
            assert_eq!(Some(unicode.as_str()), first(singletons.unicode), "{text:?}");
            assert_spells(unicode_spelling(&unicode).ok().as_deref(), unicode.as_str());
        }
        Ok(None) => assert_eq!(first(singletons.unicode), None, "{text:?}"),
        Err(error) => assert!(first(singletons.unicode).is_some() && starts_subtag(text, error.offset()), "{text:?}: {error}"),
    }
    match tag.transformed_extension() {
        Ok(Some(transformed)) => {
            assert_eq!(Some(transformed.as_str()), first(singletons.transformed), "{text:?}");
            assert_spells(transformed_spelling(&transformed).ok().as_deref(), transformed.as_str());
        }
        Ok(None) => assert_eq!(first(singletons.transformed), None, "{text:?}"),
        Err(error) => assert!(
            first(singletons.transformed).is_some() && starts_subtag(text, error.offset()),
            "{text:?}: {error}"
        ),
    }
}

/// Whether a subtag of `text` starts at byte `offset`, after a `-`.
fn starts_subtag(text: &str, offset: usize) -> bool {
    offset < text.len() && text.get(..offset).is_some_and(|before| before.ends_with('-'))
}

/// The `-u-` extension spelled from its attributes and keywords, each of the length its grammar gives, and every key finding its first keyword.
fn unicode_spelling(unicode: &UnicodeExtension<'_>) -> Result<String, fmt::Error> {
    let mut spelled = String::from("u");
    for attribute in unicode.attributes() {
        assert!((3..=8).contains(&attribute.as_str().len()), "{attribute}");
        write!(spelled, "-{attribute}")?;
    }
    let keywords: Vec<_> = unicode.keywords().collect();
    for keyword in &keywords {
        let key = keyword.key();
        assert_eq!(key.as_str().parse::<Key>().ok(), Some(key));
        write!(spelled, "-{key}")?;
        for subtag in keyword.types() {
            assert!((3..=8).contains(&subtag.as_str().len()), "{subtag}");
            write!(spelled, "-{subtag}")?;
        }
        let first: Option<Vec<ExtensionSubtag>> = keywords.iter().find(|other| other.key() == key).map(|other| other.types().collect());
        let found: Option<Vec<ExtensionSubtag>> = unicode.keyword(key).map(|found| found.types().collect());
        assert_eq!(found, first);
    }
    Ok(spelled)
}

/// The `-t-` extension spelled from its source language and fields, the source checked on its own, no separator twice and every field with a subtag.
fn transformed_spelling(transformed: &TransformedExtension<'_>) -> Result<String, fmt::Error> {
    let mut spelled = String::from("t");
    if let Some(source) = transformed.source() {
        let mut source_spelled = source.language().to_string();
        if let Some(script) = source.script() {
            write!(source_spelled, "-{script}")?;
        }
        if let Some(region) = source.region() {
            write!(source_spelled, "-{region}")?;
        }
        for variant in source.variants() {
            write!(source_spelled, "-{variant}")?;
        }
        assert_spells(Some(&source_spelled), source.as_str());
        write!(spelled, "-{source_spelled}")?;
    }
    let mut separators: Vec<FieldSeparator> = Vec::new();
    for field in transformed.fields() {
        assert!(!separators.contains(&field.separator()), "{:?}", transformed.as_str());
        separators.push(field.separator());
        assert!(field.subtags().len() >= 1);
        write!(spelled, "-{}", field.separator())?;
        for subtag in field.subtags() {
            write!(spelled, "-{subtag}")?;
        }
    }
    Ok(spelled)
}

/// The text read as the subtags of a `-u-` and a `-t-` extension of the tag `und`.
fn check_extension_text(text: &str, singletons: ExtensionSingletons) {
    for singleton in [singletons.unicode, singletons.transformed] {
        let tagged = format!("und-{singleton}-{text}");
        if let Ok(tag) = LanguageTag::parse(tagged.as_str()) {
            check_extensions(&tag, singletons);
        }
    }
}

/// The tag built from its text and the parts of its layout, as the expansion of `tag!` builds it, reads as the parsed tag in every accessor.
fn check_rebuilt(tag: &LanguageTag<&str>) {
    let text = tag.as_str();
    let layout = parse_language_tag(text);
    assert!(layout.is_ok(), "{text:?}: {layout:?}");
    let Ok(layout) = layout else {
        return;
    };
    assert_eq!(Layout::from_parts(layout.kind(), layout.ends(), layout.uniqueness()), layout, "{text:?}");
    let rebuilt = LanguageTag::from_macro(text, layout.kind(), layout.ends(), layout.uniqueness());
    assert_eq!(reading(&rebuilt), reading(tag), "{text:?}");
}

/// Every accessor of `tag` and of its normal view, written out.
fn reading(tag: &LanguageTag<&str>) -> String {
    let normal = tag.as_normal().map(|normal| {
        let extensions: Vec<_> = normal
            .extensions()
            .map(|extension| (extension.singleton(), extension.subtags().collect::<Vec<_>>(), extension.as_str()))
            .collect();
        format!(
            "{:?} {:?} {:?} {:?} {:?} {extensions:?} {:?} {:?} {:?}",
            normal.language(),
            normal.extlangs().collect::<Vec<_>>(),
            normal.script(),
            normal.region(),
            normal.variants().collect::<Vec<_>>(),
            normal.private_use().map(|private_use| private_use.subtags().collect::<Vec<_>>()),
            normal.unicode_extension().map(|unicode| unicode.map(|unicode| unicode.as_str())),
            normal
                .transformed_extension()
                .map(|transformed| transformed.map(|transformed| transformed.as_str())),
        )
    });
    format!(
        "{:?} {:?} {:?} {:?} {:?} {:?} {:?} {} {normal:?}",
        tag.kind(),
        tag.as_grandfathered(),
        tag.language(),
        tag.script(),
        tag.region(),
        tag.private_use().map(|private_use| private_use.as_str()),
        tag.check_structure(),
        tag.canonical_case(),
    )
}

/// A text accepted as a subtag value reads back as itself in some case.
fn check_value<T: FromStr + Display>(text: &str) {
    if let Ok(value) = text.parse::<T>() {
        assert!(value.to_string().eq_ignore_ascii_case(text), "{text:?}");
    }
}
