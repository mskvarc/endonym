//! Parsing a tag from its text, in every crate.

use crate::{acceptance::accepted, extension_tags::EXTENSION_TAGS, registry_corpus::registry_corpus, rfc_examples::RFC_5646_EXAMPLES, throughput::elements};
use criterion::{BenchmarkGroup, Criterion, measurement::WallTime};
use endonym::tag::LanguageTag;
use endonym_grammar::tag::parse_language_tag;
use langtag::LangTag;
use language_tags::LanguageTag as LanguageTagsTag;
use oxilangtag::LanguageTag as OxiLanguageTag;
use std::hint::black_box;

/// Single tags, from a bare primary language to one with a region, variants, an extension and private use, and a grandfathered tag.
const SINGLE_TAGS: [&str; 5] = ["en", "en-US", "zh-Hant-TW", "i-klingon", "sl-IT-rozaj-biske-1994-u-ca-gregory-x-private"];

/// Each single tag, then the registry corpus, the RFC 5646 examples and the extension tags, each parsed by every crate.
pub(crate) fn bench(criterion: &mut Criterion) {
    for text in SINGLE_TAGS {
        parse_each(criterion, &format!("parse/{text}"), &[text]);
    }
    let registry = registry_corpus();
    let registry: Vec<&str> = registry.iter().map(String::as_str).collect();
    parse_each(criterion, "parse/registry-corpus", &registry);
    parse_each(criterion, "parse/rfc-5646-examples", &RFC_5646_EXAMPLES);
    parse_each(criterion, "parse/extension-tags", &EXTENSION_TAGS);
}

/// One group named `name` that parses every tag of `corpus` with each crate, each result kept from the optimiser. It runs `endonym`'s grammar alone, `endonym` borrowing the text and copying it into its default storage, then the other three crates.
fn parse_each(criterion: &mut Criterion, name: &str, corpus: &[&str]) {
    let mut group = criterion.benchmark_group(name);
    group.throughput(elements(corpus.len()));
    parse_with(&mut group, "endonym-grammar", corpus, |text| black_box(parse_language_tag(text)).is_ok());
    parse_with(&mut group, "endonym-borrowed", corpus, |text| {
        black_box(LanguageTag::<&str>::try_from(text)).is_ok()
    });
    parse_with(&mut group, "endonym-owned", corpus, |text| black_box(text.parse::<LanguageTag>()).is_ok());
    parse_with(&mut group, "oxilangtag", corpus, |text| black_box(OxiLanguageTag::parse(text)).is_ok());
    parse_with(&mut group, "langtag", corpus, |text| black_box(LangTag::new(text)).is_ok());
    parse_with(&mut group, "language-tags", corpus, |text| black_box(LanguageTagsTag::parse(text)).is_ok());
    group.finish();
}

/// Parses every tag of `corpus` with `parses`, in `group` under `name`.
fn parse_with(group: &mut BenchmarkGroup<'_, WallTime>, name: &str, corpus: &[&str], parses: impl Fn(&str) -> bool) {
    group.bench_function(name, |bencher| bencher.iter(|| accepted(corpus, &parses)));
}
