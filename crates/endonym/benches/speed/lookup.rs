//! Lookup and filtering (RFC 4647 sections 3.3 and 3.4) of 100 available tags against priority lists of ten ranges.
//!
//! None of the other three crates offers lookup or filtering against a priority list.

use crate::lookup_lists::{BASIC_FILTER_PRIORITY_LIST, EXTENDED_FILTER_PRIORITY_LIST, LOOKUP_PRIORITY_LIST, available_tags};
use criterion::Criterion;
use endonym::{
    range::{BasicRange, ExtendedRange, LookupTrim, filter_basic, filter_extended, lookup},
    tag::LanguageTag,
};
use std::hint::black_box;

/// Lookup, basic filtering and extended filtering over the available tags, each parsed beforehand.
pub(crate) fn bench(criterion: &mut Criterion) {
    let available: Vec<LanguageTag> = available_tags().iter().filter_map(|text| text.parse().ok()).collect();
    let lookup_list: Vec<BasicRange> = LOOKUP_PRIORITY_LIST.iter().filter_map(|text| text.parse().ok()).collect();
    let basic_list: Vec<BasicRange> = BASIC_FILTER_PRIORITY_LIST.iter().filter_map(|text| text.parse().ok()).collect();
    let extended_list: Vec<ExtendedRange> = EXTENDED_FILTER_PRIORITY_LIST.iter().filter_map(|text| text.parse().ok()).collect();
    let mut group = criterion.benchmark_group("matching");
    group.bench_function("lookup", |bencher| {
        bencher.iter(|| lookup(black_box(&lookup_list), black_box(&available), LookupTrim::KeepAll));
    });
    group.bench_function("filter-basic", |bencher| {
        bencher.iter(|| filter_basic(black_box(&basic_list), black_box(&available)).count());
    });
    group.bench_function("filter-extended", |bencher| {
        bencher.iter(|| filter_extended(black_box(&extended_list), black_box(&available)).count());
    });
    group.finish();
}
