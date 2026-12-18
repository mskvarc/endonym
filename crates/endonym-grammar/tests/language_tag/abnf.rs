//! Tags generated from the ABNF of RFC 5646 section 2.1 parse into the parts they were generated from, their `-u-` and `-t-` extensions are read or refused at one of their subtags, and no text makes the parser misbehave.

use crate::components::{Components, components};
use endonym_grammar::{
    extension::{parse_transformed_extension, parse_unicode_extension},
    range::{parse_basic_range, parse_extended_range},
    tag::{Expected, ExtensionSplit, MAX_LENGTH, ParseErrorKind, SubtagUniqueness, TagKind, parse_language_tag},
};
use proptest::{collection::vec, option, prelude::*, sample::select};
use std::iter;

/// The parts of a generated `langtag`, each subtag in the case it was generated in and without its leading `-`.
#[derive(Debug, Clone)]
struct Langtag {
    /// The primary language subtag, two or three letters before extended language subtags or four to eight letters alone.
    language: String,
    /// The extended language subtags; up to three, two of them in positions RFC 5646 section 2.2.2 reserves.
    extlangs: Vec<String>,
    /// The script subtag of four letters; `None` for a tag without one.
    script: Option<String>,
    /// The region subtag, two letters or three digits; `None` for a tag without one.
    region: Option<String>,
    /// The variant subtags; one may repeat.
    variants: Vec<String>,
    /// Each extension as its singleton and its subtags; a singleton may repeat.
    extensions: Vec<(String, Vec<String>)>,
    /// The private use subtags after `x`; empty when the tag has no private use section.
    private_use: Vec<String>,
}

impl Langtag {
    /// The extensions as text, each led by `-`.
    fn extensions_text(&self) -> String {
        led(self.extensions.iter().flat_map(|(singleton, subtags)| iter::once(singleton).chain(subtags)))
    }

    /// The private use section as text, led by `-`; empty when there is none.
    fn private_use_text(&self) -> String {
        if self.private_use.is_empty() {
            String::new()
        } else {
            format!("-x{}", led(&self.private_use))
        }
    }

    /// The tag as text, each subtag in the case it was generated in.
    fn text(&self) -> String {
        format!(
            "{}{}{}{}{}{}{}",
            self.language,
            led(&self.extlangs),
            led(&self.script),
            led(&self.region),
            led(&self.variants),
            self.extensions_text(),
            self.private_use_text()
        )
    }
}

/// The subtags, each led by `-`.
fn led<'s>(subtags: impl IntoIterator<Item = &'s String>) -> String {
    subtags.into_iter().flat_map(|subtag| ["-", subtag.as_str()]).collect()
}

/// A well-formed `langtag` in mixed case, with up to three extended language subtags, repeated variants and repeated singletons among its possibilities.
fn langtag() -> impl Strategy<Value = Langtag> {
    let language = prop_oneof![("[a-zA-Z]{2,3}", vec("[a-zA-Z]{3}", 0..=3)), ("[a-zA-Z]{4,8}", Just(Vec::new()))];
    let region = prop_oneof!["[a-zA-Z]{2}", "[0-9]{3}"];
    let variant = prop_oneof![
        "[a-zA-Z0-9]{5,8}",
        "[0-9][a-zA-Z0-9]{3}",
        select(&["rozaj", "ROZAJ", "1996"][..]).prop_map(String::from),
    ];
    let extension = ("[0-9a-wyzA-WYZ]", vec("[a-zA-Z0-9]{2,8}", 1..4));
    let private_use = prop_oneof![Just(Vec::new()), vec("[a-zA-Z0-9]{1,8}", 1..4)];
    (
        language,
        option::of("[a-zA-Z]{4}"),
        option::of(region),
        vec(variant, 0..4),
        vec(extension, 0..4),
        private_use,
    )
        .prop_map(|((language, extlangs), script, region, variants, extensions, private_use)| Langtag {
            language,
            extlangs,
            script,
            region,
            variants,
            extensions,
            private_use,
        })
}

/// Whether a variant or a singleton of `tag` repeats, as the layout of its text records.
fn uniqueness(tag: &Langtag) -> SubtagUniqueness {
    let singletons: Vec<&String> = tag.extensions.iter().map(|(singleton, _)| singleton).collect();
    if repeats(&tag.variants.iter().collect::<Vec<_>>()) || repeats(&singletons) {
        SubtagUniqueness::Duplicated
    } else {
        SubtagUniqueness::Unique
    }
}

/// Whether a subtag occurs twice, compared case-insensitively.
fn repeats(subtags: &[&String]) -> bool {
    subtags
        .iter()
        .enumerate()
        .any(|(index, subtag)| subtags.iter().skip(index + 1).any(|other| other.eq_ignore_ascii_case(subtag)))
}

/// Text close to tags, made of the characters of tags and a few others, with runs long enough to break the length limits of subtags.
fn near_tag_text() -> impl Strategy<Value = String> {
    prop_oneof!["[a-zA-Z0-9-]{0,40}", "[a-zA-Z0-9_ ü-]{0,40}", "[xXiI0-9a-c-]{0,24}", any::<String>()]
}

/// Subtags of every shape the grammar tells apart and the pieces of the grandfathered tags, from which texts that break a tag in a well-formed subtag are made.
const SUBTAG_TOKENS: [&str; 30] = [
    "a", "B", "i", "u", "t", "x", "X", "1", "en", "zh", "abc", "min", "nan", "Latn", "abcde", "DE", "419", "1996", "1ab", "rozaj", "abcdefgh", "12345678",
    "ca", "gregory", "art", "lojban", "cel", "klingon", "sgn", "BE",
];

/// Texts made of well-formed subtags, most of them misplaced somewhere.
fn subtag_sequence() -> impl Strategy<Value = String> {
    vec(select(&SUBTAG_TOKENS[..]), 1..12).prop_map(|subtags| subtags.join("-"))
}

/// A subtag the grammar accepts where it expects `expected`, with what has to follow it for the tag to end; `None` for the end of the input.
const fn sample(expected: Expected) -> Option<&'static str> {
    match expected {
        Expected::Language => Some("en"),
        Expected::Extlang => Some("abc"),
        Expected::Script => Some("Latn"),
        Expected::Region => Some("DE"),
        Expected::Variant => Some("rozaj"),
        Expected::Singleton => Some("a-bb"),
        Expected::ExtensionSubtag => Some("bb"),
        Expected::PrivateUse => Some("x-a"),
        Expected::PrivateUseSubtag => Some("a"),
        Expected::End => None,
    }
}

proptest! {
    /// Each item the error names is one the grammar takes there, so writing it at the offset gives a well-formed tag.
    #[test]
    fn every_item_a_misplaced_subtag_expects_makes_a_tag_at_its_offset(text in subtag_sequence()) {
        if let Err(error) = parse_language_tag(&text)
            && let ParseErrorKind::Misplaced { expected } = error.kind()
        {
            prop_assert!(!expected.is_empty());
            let before = text.get(..error.offset()).ok_or_else(|| TestCaseError::fail("offset off a character boundary"))?;
            for item in expected.iter() {
                let candidate = sample(item).map_or_else(|| before.trim_end_matches('-').to_owned(), |subtag| format!("{before}{subtag}"));
                prop_assert!(parse_language_tag(&candidate).is_ok(), "{text:?} expects {item:?} at {}: {candidate:?}", error.offset());
            }
        }
    }

    #[test]
    fn a_generated_langtag_parses_into_its_parts(tag in langtag()) {
        let text = tag.text();
        let layout = parse_language_tag(&text).map_err(|error| TestCaseError::fail(format!("{text}: {error}")))?;
        if let TagKind::Grandfathered(grandfathered) = layout.kind() {
            prop_assert!(grandfathered.as_str().eq_ignore_ascii_case(&text));
        } else {
            let expected = Components {
                language: &tag.language,
                extlangs: &led(&tag.extlangs),
                script: &led(&tag.script),
                region: &led(&tag.region),
                variants: &led(&tag.variants),
                extensions: &tag.extensions_text(),
                private_use: &tag.private_use_text(),
            };
            prop_assert_eq!(components(&text), expected);
            prop_assert_eq!(layout.uniqueness(), uniqueness(&tag));
        }
    }

    #[test]
    fn a_generated_private_use_tag_is_a_private_use_tag(subtags in vec("[a-zA-Z0-9]{1,8}", 1..6), singleton in "[xX]") {
        let text = format!("{singleton}{}", led(&subtags));
        prop_assert_eq!(parse_language_tag(&text).map(|layout| layout.kind()), Ok(TagKind::PrivateUse));
    }

    #[test]
    fn a_generated_tag_is_a_basic_and_an_extended_range(
        text in prop_oneof![
            langtag().prop_map(|tag| tag.text()),
            ("[xX]", vec("[a-zA-Z0-9]{1,8}", 1..6)).prop_map(|(singleton, subtags)| format!("{singleton}{}", led(&subtags))),
        ]
    ) {
        prop_assert_eq!(parse_basic_range(&text), Ok(()));
        prop_assert_eq!(parse_extended_range(&text), Ok(()));
    }

    #[test]
    fn the_extension_grammars_read_or_refuse_a_generated_tag_at_a_subtag_of_its_extensions(
        (tag, singleton) in (langtag(), "[tTuU]")
    ) {
        let mut tag = tag;
        if let Some((first, _)) = tag.extensions.first_mut() {
            *first = singleton;
        }
        let text = tag.text();
        let layout = parse_language_tag(&text).map_err(|error| TestCaseError::fail(format!("{text}: {error}")))?;
        if layout.kind() == TagKind::Normal {
            let span = text.get(layout.extensions()).ok_or_else(|| TestCaseError::fail("extensions off character boundaries"))?;
            let split = ExtensionSplit::new(&text, &layout);
            let starts_subtag = |offset: usize| layout.extensions().contains(&offset) && text.get(..offset).is_some_and(|before| before.ends_with('-'));
            let has = |letter: char| split.clone().any(|extension| extension.singleton().eq_ignore_ascii_case(&letter));
            match parse_unicode_extension(split.clone()) {
                Ok(Some(extension)) => prop_assert!(span.contains(extension.as_str())),
                Ok(None) => prop_assert!(!has('u')),
                Err(error) => prop_assert!(starts_subtag(error.offset()), "{text}: {error}"),
            }
            match parse_transformed_extension(split.clone()) {
                Ok(Some(extension)) => prop_assert!(span.contains(extension.as_str())),
                Ok(None) => prop_assert!(!has('t')),
                Err(error) => prop_assert!(starts_subtag(error.offset()), "{text}: {error}"),
            }
        }
    }

    #[test]
    fn case_never_changes_the_layout(tag in langtag()) {
        let text = tag.text();
        let layout = parse_language_tag(&text);
        prop_assert_eq!(parse_language_tag(&text.to_ascii_uppercase()), layout);
        prop_assert_eq!(parse_language_tag(&text.to_ascii_lowercase()), layout);
    }

    #[test]
    fn an_accepted_text_is_located_by_its_layout_and_a_rejected_one_by_its_defect(text in near_tag_text()) {
        match parse_language_tag(&text) {
            Ok(layout) => {
                prop_assert!(text.split('-').all(|subtag| (1..=8).contains(&subtag.len()) && subtag.bytes().all(|byte| byte.is_ascii_alphanumeric())));
                let spans = [layout.language(), layout.extlangs(), layout.script(), layout.region(), layout.variants(), layout.extensions()];
                prop_assert!(spans.iter().all(|span| span.start <= span.end && text.get(span.clone()).is_some()));
                prop_assert!(spans.windows(2).all(|pair| pair[0].end == pair[1].start));
            }
            Err(error) => {
                let offset = error.offset();
                let (before, after) = text.split_at_checked(offset).unwrap_or_else(|| panic!("{text:?}: offset {offset} is not a character boundary"));
                let subtag = after.split('-').next().unwrap();
                match error.kind() {
                    ParseErrorKind::Empty => prop_assert!(text.is_empty()),
                    ParseErrorKind::EmptySubtag => prop_assert!(subtag.is_empty() && (before.is_empty() || before.ends_with('-'))),
                    ParseErrorKind::InvalidCharacter(character) => prop_assert!(after.starts_with(character) && !character.is_ascii_alphanumeric()),
                    ParseErrorKind::SubtagTooLong => prop_assert!(subtag.len() > 8),
                    ParseErrorKind::TooLong => prop_assert!(text.len() > MAX_LENGTH),
                    ParseErrorKind::Misplaced { expected } => prop_assert!(!expected.is_empty() && (1..=8).contains(&subtag.len())),
                    ParseErrorKind::TooManyExtlangs => prop_assert_eq!(subtag.len(), 3),
                    ParseErrorKind::EmptyExtension | ParseErrorKind::EmptyPrivateUse => prop_assert_eq!(subtag.len(), 1),
                    other => prop_assert!(false, "unknown kind {other:?}"),
                }
            }
        }
    }
}
