//! Owned tags in each storage, parsed from a text copied into the storage and cloned once parsed.

use compact_str::CompactString;
use criterion::{BenchmarkGroup, Criterion, measurement::WallTime};
use endonym::tag::{LanguageTag, TagText};
use std::hint::black_box;

/// A short tag, a tag of three subtags, and a tag of 45 bytes, longer than the 23 bytes the default storage `TagText` and the 24 bytes `CompactString` keep inline.
const TAGS: [&str; 3] = ["en-US", "zh-Hant-TW", "sl-IT-rozaj-biske-1994-u-ca-gregory-x-private"];

/// For each tag, parsing it into each storage (the copy and its release included), then cloning the parsed tag in each storage.
pub(crate) fn bench(criterion: &mut Criterion) {
    for text in TAGS {
        let mut parse = criterion.benchmark_group(format!("storage/parse/{text}"));
        parse.bench_function("TagText", |bencher| bencher.iter(|| LanguageTag::parse(TagText::from(black_box(text)))));
        parse.bench_function("Box<str>", |bencher| bencher.iter(|| LanguageTag::parse(Box::<str>::from(black_box(text)))));
        parse.bench_function("CompactString", |bencher| {
            bencher.iter(|| LanguageTag::parse(CompactString::new(black_box(text))));
        });
        parse.bench_function("String", |bencher| bencher.iter(|| LanguageTag::parse(String::from(black_box(text)))));
        parse.bench_function("&str", |bencher| bencher.iter(|| LanguageTag::parse(black_box(text))));
        parse.finish();
        let mut clone = criterion.benchmark_group(format!("storage/clone/{text}"));
        clone_in(&mut clone, "TagText", TagText::from(text));
        clone_in(&mut clone, "Box<str>", Box::<str>::from(text));
        clone_in(&mut clone, "CompactString", CompactString::new(text));
        clone_in(&mut clone, "String", String::from(text));
        clone_in(&mut clone, "&str", text);
        clone.finish();
    }
}

/// Clones, and drops, the tag `text` holds, in the group `group` under `name`.
fn clone_in<S: AsRef<str> + Clone>(group: &mut BenchmarkGroup<'_, WallTime>, name: &str, text: S) {
    if let Ok(tag) = LanguageTag::parse(text) {
        group.bench_function(name, |bencher| bencher.iter(|| tag.clone()));
    }
}
