//! Extensions generated from the grammars of Unicode Technical Standard #35 section 3.2 and RFC 6497 section 2.2 read back into their parts, and extensions broken in one place refused where they break.

use crate::tag_extensions::extensions;
use endonym_grammar::extension::{
    TransformedExtensionSpan,
    TransformedParseErrorKind,
    UnicodeExtensionSpan,
    UnicodeParseErrorKind,
    parse_transformed_extension,
    parse_unicode_extension,
};
use proptest::{
    collection::{btree_set, vec},
    option,
    prelude::*,
};
use std::iter;

/// Where the singleton of the one extension of the generated tags `und-...` starts.
const SINGLETON_OFFSET: usize = 4;

/// A generated `-u-` extension, each subtag in the case it was generated in.
#[derive(Debug, Clone)]
struct Unicode {
    /// The attribute subtags before the first key, three to eight characters each; empty when the extension opens with a keyword.
    attributes: Vec<String>,
    /// The keywords, each a key and its type subtags; a key may repeat.
    keywords: Vec<(String, Vec<String>)>,
}

/// A generated source language of a `-t-` extension.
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

impl Unicode {
    /// The extension as text, from its singleton.
    fn text(&self) -> String {
        format!("u{}{}", led(&self.attributes), parts_led(&self.keywords))
    }

    /// Byte offset of the key of keyword `index` in the tag `und-...`.
    fn key_offset(&self, index: usize) -> usize {
        SINGLETON_OFFSET + 1 + led(&self.attributes).len() + parts_led(&self.keywords[..index]).len() + 1
    }
}

impl Source {
    /// The source language as the tag writes it, from its language subtag through its last variant.
    fn text(&self) -> String {
        format!("{}{}{}{}", self.language, led(&self.script), led(&self.region), led(&self.variants))
    }
}

impl Transformed {
    /// The extension as text, from its singleton.
    fn text(&self) -> String {
        let source = self.source.as_ref().map_or_else(String::new, |source| format!("-{}", source.text()));
        format!("t{source}{}", parts_led(&self.fields))
    }

    /// Byte offset in the tag `und-...` of the subtag after the extension's first `fields` fields.
    fn field_offset(&self, fields: usize) -> usize {
        let source = self.source.as_ref().map_or(0, |source| source.text().len() + 1);
        SINGLETON_OFFSET + 1 + source + parts_led(&self.fields[..fields]).len() + 1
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

/// The `-u-` extension of the tag `text`.
fn unicode_span(text: &str) -> Result<Option<UnicodeExtensionSpan<'_>>, TestCaseError> {
    let split = extensions(text).map_err(|error| TestCaseError::fail(error.to_string()))?;
    parse_unicode_extension(split).map_err(|error| TestCaseError::fail(error.to_string()))
}

/// The `-t-` extension of the tag `text`.
fn transformed_span(text: &str) -> Result<Option<TransformedExtensionSpan<'_>>, TestCaseError> {
    let split = extensions(text).map_err(|error| TestCaseError::fail(error.to_string()))?;
    parse_transformed_extension(split).map_err(|error| TestCaseError::fail(error.to_string()))
}

proptest! {
    #[test]
    fn a_generated_u_extension_splits_into_its_attributes_and_keywords(generated in unicode()) {
        let text = format!("und-{}", generated.text());
        let span = unicode_span(&text)?.ok_or_else(|| TestCaseError::fail("no -u- extension"))?;
        prop_assert_eq!(span.as_str(), generated.text());
        prop_assert_eq!(span.attributes(), led(&generated.attributes));
        let keywords: Vec<(&str, String)> = span.keywords().map(|keyword| (keyword.key(), keyword.types().to_owned())).collect();
        let expected: Vec<(&str, String)> = generated.keywords.iter().map(|(key, types)| (key.as_str(), led(types))).collect();
        prop_assert_eq!(keywords, expected);
    }

    #[test]
    fn a_u_extension_with_one_key_ending_in_a_digit_is_refused_at_that_key(
        (generated, index, broken) in unicode()
            .prop_filter("a keyword to break", |generated| !generated.keywords.is_empty())
            .prop_flat_map(|generated| {
                let count = generated.keywords.len();
                (Just(generated), 0..count, "[a-zA-Z0-9][0-9]")
            })
    ) {
        let mut broken_extension = generated;
        broken_extension.keywords[index].0 = broken;
        let text = format!("und-{}", broken_extension.text());
        let split = extensions(&text).map_err(|error| TestCaseError::fail(error.to_string()))?;
        let error = parse_unicode_extension(split).err().map(|error| (error.offset(), error.kind()));
        prop_assert_eq!(error, Some((broken_extension.key_offset(index), UnicodeParseErrorKind::InvalidKey)));
    }

    #[test]
    fn a_generated_t_extension_splits_into_its_source_and_fields(generated in transformed()) {
        let text = format!("und-{}", generated.text());
        let span = transformed_span(&text)?.ok_or_else(|| TestCaseError::fail("no -t- extension"))?;
        prop_assert_eq!(span.as_str(), generated.text());
        let source = span.source().map(|source| {
            (
                source.as_str().to_owned(),
                source.language(),
                source.script(),
                source.region(),
                source.variants().to_owned(),
            )
        });
        let expected_source = generated.source.as_ref().map(|source| {
            (source.text(), source.language.as_str(), source.script.as_deref(), source.region.as_deref(), led(&source.variants))
        });
        prop_assert_eq!(source, expected_source);
        let fields: Vec<(&str, String)> = span.fields().map(|field| (field.separator(), field.subtags().to_owned())).collect();
        let expected: Vec<(&str, String)> = generated.fields.iter().map(|(separator, subtags)| (separator.as_str(), led(subtags))).collect();
        prop_assert_eq!(fields, expected);
    }

    #[test]
    fn a_t_extension_repeating_a_separator_in_another_case_is_refused_at_the_repeat(
        (generated, index) in transformed()
            .prop_filter("a field to repeat", |generated| !generated.fields.is_empty())
            .prop_flat_map(|generated| {
                let count = generated.fields.len();
                (Just(generated), 0..count)
            })
    ) {
        let mut repeated = generated;
        let separator = repeated.fields[index].0.to_ascii_uppercase();
        let generated_fields = repeated.fields.len();
        repeated.fields.push((separator, vec!["abc".to_owned()]));
        let text = format!("und-{}", repeated.text());
        let split = extensions(&text).map_err(|error| TestCaseError::fail(error.to_string()))?;
        let error = parse_transformed_extension(split).err().map(|error| (error.offset(), error.kind()));
        prop_assert_eq!(error, Some((repeated.field_offset(generated_fields), TransformedParseErrorKind::DuplicateFieldSeparator)));
    }

    #[test]
    fn a_t_extension_with_a_field_emptied_is_refused_at_its_separator(
        (generated, index) in transformed()
            .prop_filter("a field to empty", |generated| !generated.fields.is_empty())
            .prop_flat_map(|generated| {
                let count = generated.fields.len();
                (Just(generated), 0..count)
            })
    ) {
        let mut emptied = generated;
        emptied.fields[index].1.clear();
        let text = format!("und-{}", emptied.text());
        let split = extensions(&text).map_err(|error| TestCaseError::fail(error.to_string()))?;
        let error = parse_transformed_extension(split).err().map(|error| (error.offset(), error.kind()));
        prop_assert_eq!(error, Some((emptied.field_offset(index), TransformedParseErrorKind::EmptyField)));
    }
}
