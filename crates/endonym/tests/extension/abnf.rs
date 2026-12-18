//! Extensions generated from the grammars of Unicode Technical Standard #35 section 3.2 and RFC 6497 section 2.2 read back through typed values.

use endonym::{
    extension::{Key, UnicodeParseError},
    tag::LanguageTag,
};
use proptest::{
    collection::{btree_set, vec},
    option,
    prelude::*,
};
use std::iter;

/// A generated `-u-` extension, each subtag in the case it was generated in.
#[derive(Debug, Clone)]
struct Unicode {
    /// The attribute subtags before the first key, three to eight characters each; empty when the extension opens with a keyword.
    attributes: Vec<String>,
    /// The keywords, each a key and its type subtags; a key may repeat.
    keywords: Vec<(String, Vec<String>)>,
}

/// A generated source language of a `-t-` extension, each subtag in the case it was generated in.
#[derive(Debug, Clone)]
struct Source {
    /// The language subtag that opens the source, two to eight letters.
    language: String,
    /// The script subtag of four letters; `None` for a source without one.
    script: Option<String>,
    /// The region subtag, two letters or three digits; `None` for a source without one.
    region: Option<String>,
    /// The variant subtags in written order, up to two.
    variants: Vec<String>,
}

/// A generated `-t-` extension.
#[derive(Debug, Clone)]
struct Transformed {
    /// The source language that opens the extension; `None` for an extension of fields only.
    source: Option<Source>,
    /// The fields, each a separator and its subtags; no separator repeats.
    fields: Vec<(String, Vec<String>)>,
}

/// The subtags, each led by `-`.
fn led<'s>(subtags: impl IntoIterator<Item = &'s String>) -> String {
    subtags.into_iter().flat_map(|subtag| ["-", subtag.as_str()]).collect()
}

/// Each part with its subtags, all led by `-`.
fn parts_led(parts: &[(String, Vec<String>)]) -> String {
    led(parts.iter().flat_map(|(first, rest)| iter::once(first).chain(rest)))
}

/// `subtags` in lowercase, the case the typed values of an extension hold.
fn lowercase(subtags: &[String]) -> Vec<String> {
    subtags.iter().map(|subtag| subtag.to_ascii_lowercase()).collect()
}

/// `parts` with every subtag in lowercase, the case the typed values of an extension hold.
fn lowercase_parts(parts: &[(String, Vec<String>)]) -> Vec<(String, Vec<String>)> {
    parts.iter().map(|(first, rest)| (first.to_ascii_lowercase(), lowercase(rest))).collect()
}

impl Unicode {
    /// The extension as text, from its singleton.
    fn text(&self) -> String {
        format!("u{}{}", led(&self.attributes), parts_led(&self.keywords))
    }
}

impl Transformed {
    /// The extension as text, from its singleton.
    fn text(&self) -> String {
        let source = self.source.as_ref().map_or_else(String::new, |source| {
            format!("-{}{}{}{}", source.language, led(&source.script), led(&source.region), led(&source.variants))
        });
        format!("t{source}{}", parts_led(&self.fields))
    }
}

/// `-u-` extensions of attributes and then keywords whose keys may repeat, with at least one of either.
fn unicode() -> impl Strategy<Value = Unicode> {
    let keyword = ("[a-zA-Z0-9][a-zA-Z]", vec("[a-zA-Z0-9]{3,8}", 0..3));
    (vec("[a-zA-Z0-9]{3,8}", 0..3), vec(keyword, 0..4))
        .prop_filter("an extension holds a subtag", |(attributes, keywords)| {
            !attributes.is_empty() || !keywords.is_empty()
        })
        .prop_map(|(attributes, keywords)| Unicode { attributes, keywords })
}

/// `-t-` extensions of an optional source language and then fields with distinct separators, with at least one of either.
fn transformed() -> impl Strategy<Value = Transformed> {
    let source = (
        "[a-zA-Z]{2,8}",
        option::of("[a-zA-Z]{4}"),
        option::of(prop_oneof!["[a-zA-Z]{2}", "[0-9]{3}"]),
        vec(prop_oneof!["[a-zA-Z0-9]{5,8}", "[0-9][a-zA-Z0-9]{3}"], 0..3),
    )
        .prop_map(|(language, script, region, variants)| Source {
            language,
            script,
            region,
            variants,
        });
    let fields = btree_set("[a-z][0-9]", 0..4)
        .prop_flat_map(|separators| {
            let count = separators.len();
            (Just(separators), vec(vec("[a-zA-Z0-9]{3,8}", 1..3), count))
        })
        .prop_map(|(separators, subtags)| separators.into_iter().zip(subtags).collect::<Vec<_>>());
    (option::of(source), fields)
        .prop_filter("an extension holds a subtag", |(source, fields)| source.is_some() || !fields.is_empty())
        .prop_map(|(source, fields)| Transformed { source, fields })
}

proptest! {
    #[test]
    fn a_generated_u_extension_reads_back_its_attributes_and_keywords(generated in unicode()) {
        let text = format!("und-{}", generated.text());
        let tag = LanguageTag::parse(text.as_str()).map_err(|rejected| TestCaseError::fail(rejected.to_string()))?;
        let unicode = tag.unicode_extension().map_err(|error| TestCaseError::fail(error.to_string()))?;
        let unicode = unicode.ok_or_else(|| TestCaseError::fail("no -u- extension"))?;
        prop_assert_eq!(unicode.as_str(), generated.text());
        let attributes: Vec<String> = unicode.attributes().map(|attribute| attribute.to_string()).collect();
        prop_assert_eq!(attributes, lowercase(&generated.attributes));
        let keywords: Vec<(String, Vec<String>)> = unicode
            .keywords()
            .map(|keyword| (keyword.key().to_string(), keyword.types().map(|subtag| subtag.to_string()).collect()))
            .collect();
        let expected = lowercase_parts(&generated.keywords);
        prop_assert_eq!(&keywords, &expected);
        for (key, _) in &expected {
            let first = expected.iter().find(|(other, _)| other == key).map(|(_, types)| types);
            let parsed: Key = key.parse().map_err(|error: UnicodeParseError| TestCaseError::fail(error.to_string()))?;
            let found = unicode
                .keyword(parsed)
                .map(|keyword| keyword.types().map(|subtag| subtag.to_string()).collect::<Vec<_>>());
            prop_assert_eq!(found.as_ref(), first);
        }
    }

    #[test]
    fn a_generated_t_extension_reads_back_its_source_and_fields(generated in transformed()) {
        let text = format!("und-{}", generated.text());
        let tag = LanguageTag::parse(text.as_str()).map_err(|rejected| TestCaseError::fail(rejected.to_string()))?;
        let transformed = tag.transformed_extension().map_err(|error| TestCaseError::fail(error.to_string()))?;
        let transformed = transformed.ok_or_else(|| TestCaseError::fail("no -t- extension"))?;
        prop_assert_eq!(transformed.as_str(), generated.text());
        let source = transformed.source().map(|source| {
            (
                source.language().to_string(),
                source.script().map(|script| script.to_string().to_ascii_lowercase()),
                source.region().map(|region| region.to_string().to_ascii_lowercase()),
                source.variants().map(|variant| variant.to_string()).collect::<Vec<_>>(),
            )
        });
        let expected_source = generated.source.as_ref().map(|source| {
            (
                source.language.to_ascii_lowercase(),
                source.script.as_ref().map(|script| script.to_ascii_lowercase()),
                source.region.as_ref().map(|region| region.to_ascii_lowercase()),
                lowercase(&source.variants),
            )
        });
        prop_assert_eq!(source, expected_source);
        let fields: Vec<(String, Vec<String>)> = transformed
            .fields()
            .map(|field| (field.separator().to_string(), field.subtags().map(|subtag| subtag.to_string()).collect()))
            .collect();
        prop_assert_eq!(fields, lowercase_parts(&generated.fields));
    }

    #[test]
    fn a_tag_with_both_extensions_reads_each(unicode in unicode(), transformed in transformed()) {
        let text = format!("und-{}-{}", transformed.text(), unicode.text());
        let tag = LanguageTag::parse(text.as_str()).map_err(|rejected| TestCaseError::fail(rejected.to_string()))?;
        let read_unicode = tag.unicode_extension().map_err(|error| TestCaseError::fail(error.to_string()))?;
        let read_transformed = tag.transformed_extension().map_err(|error| TestCaseError::fail(error.to_string()))?;
        prop_assert_eq!(read_unicode.map(|extension| extension.as_str().to_owned()), Some(unicode.text()));
        prop_assert_eq!(read_transformed.map(|extension| extension.as_str().to_owned()), Some(transformed.text()));
    }
}
