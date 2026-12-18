//! Reading every component of a parsed tag.
//!
//! `langtag` is left out, because its accessors expect the component they read to be present and not every tag of the inputs has every component.

use crate::{extension_tags::EXTENSION_TAGS, rfc_examples::RFC_5646_EXAMPLES, throughput::elements};
use criterion::Criterion;
use endonym::tag::LanguageTag;
use language_tags::LanguageTag as LanguageTagsTag;
use oxilangtag::LanguageTag as OxiLanguageTag;
use std::hint::black_box;

/// Reads every component of each RFC 5646 example and extension tag, parsed beforehand by each crate.
pub(crate) fn bench(criterion: &mut Criterion) {
    let texts: Vec<&str> = RFC_5646_EXAMPLES.iter().chain(&EXTENSION_TAGS).copied().collect();
    let endonym_tags: Vec<LanguageTag<&str>> = texts.iter().filter_map(|text| LanguageTag::try_from(*text).ok()).collect();
    let oxilangtag_tags: Vec<OxiLanguageTag<&str>> = texts.iter().filter_map(|text| OxiLanguageTag::parse(*text).ok()).collect();
    let language_tags_tags: Vec<LanguageTagsTag> = texts.iter().filter_map(|text| LanguageTagsTag::parse(text).ok()).collect();
    let mut group = criterion.benchmark_group("accessors/rfc-5646-examples-and-extension-tags");
    group.throughput(elements(endonym_tags.len()));
    group.bench_function("endonym", |bencher| bencher.iter(|| endonym_tags.iter().for_each(read_endonym)));
    group.throughput(elements(oxilangtag_tags.len()));
    group.bench_function("oxilangtag", |bencher| bencher.iter(|| oxilangtag_tags.iter().for_each(read_oxilangtag)));
    group.throughput(elements(language_tags_tags.len()));
    group.bench_function("language-tags", |bencher| {
        bencher.iter(|| language_tags_tags.iter().for_each(read_language_tags));
    });
    group.finish();
}

/// Reads the language, extended languages, script, region, variants and private use subtags of `tag` as typed values, and each extension as its singleton and its text, as the other crates give it.
fn read_endonym(tag: &LanguageTag<&str>) {
    if let Some(normal) = tag.as_normal() {
        consume(normal.language());
        normal.extlangs().for_each(consume);
        consume(normal.script());
        consume(normal.region());
        normal.variants().for_each(consume);
        normal.extensions().for_each(|extension| consume((extension.singleton(), extension.as_str())));
    }
    if let Some(private_use) = tag.private_use() {
        private_use.subtags().for_each(consume);
    }
}

/// Reads the same components of `tag` as [`read_endonym`], as text.
fn read_oxilangtag(tag: &OxiLanguageTag<&str>) {
    consume(tag.primary_language());
    tag.extended_language_subtags().for_each(consume);
    consume(tag.script());
    consume(tag.region());
    tag.variant_subtags().for_each(consume);
    tag.extension_subtags().for_each(consume);
    tag.private_use_subtags().for_each(consume);
}

/// Reads the same components of `tag` as [`read_endonym`], as text.
fn read_language_tags(tag: &LanguageTagsTag) {
    consume(tag.primary_language());
    tag.extended_language_subtags().for_each(consume);
    consume(tag.script());
    consume(tag.region());
    tag.variant_subtags().for_each(consume);
    tag.extension_subtags().for_each(consume);
    tag.private_use_subtags().for_each(consume);
}

/// Hands `value` to [`black_box`], so reading it cannot be optimised away.
fn consume<T>(value: T) {
    black_box(value);
}
