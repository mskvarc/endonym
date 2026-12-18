//! The canonical form of RFC 5646 section 4.5, against each crate's own registry.
//!
//! `language-tags` 0.3.2 bundles the registry of its 2021 release, `endonym` that of File-Date 2026-11-30; both replace whole redundant and grandfathered tags and deprecated subtags.

use crate::{registry_corpus::registry_corpus, throughput::elements};
use criterion::Criterion;
use endonym::{
    registry::{BundledRegistry, canonical_form},
    tag::LanguageTag,
};
use language_tags::LanguageTag as LanguageTagsTag;
use std::hint::black_box;

/// Puts every tag of the registry corpus, parsed beforehand, into canonical form.
pub(crate) fn bench(criterion: &mut Criterion) {
    let corpus = registry_corpus();
    let endonym_tags: Vec<LanguageTag<&str>> = corpus.iter().filter_map(|text| LanguageTag::try_from(text.as_str()).ok()).collect();
    let language_tags_tags: Vec<LanguageTagsTag> = corpus.iter().filter_map(|text| LanguageTagsTag::parse(text).ok()).collect();
    let mut group = criterion.benchmark_group("canonical-form/registry-corpus");
    group.throughput(elements(endonym_tags.len()));
    group.bench_function("endonym", |bencher| {
        bencher.iter(|| {
            endonym_tags
                .iter()
                .filter(|tag| black_box(canonical_form(&BundledRegistry, *tag)).is_ok())
                .count()
        });
    });
    group.throughput(elements(language_tags_tags.len()));
    group.bench_function("language-tags", |bencher| {
        bencher.iter(|| language_tags_tags.iter().filter(|tag| black_box(tag.canonicalize()).is_ok()).count());
    });
    group.finish();
}
