//! Reads any text as a registry in the record-jar format and loads it as one. It checks that nothing panics, that every record, field and body of an accepted text is found at its offset in the text, that dates and ranges spell their body back, that a refusal points at a character boundary, and that every record of a loaded registry is found by its subtags or tag. The loaded registry validates, advises on and puts into canonical and extlang form tags of its own subtags and fixed tags, each canonical form its own.
#![no_main]

use endonym::{
    build::TagParts,
    registry::{OwnedRegistry, SubtagRegistry, advise, canonical_form, extlang_form, validate},
    tag::{LanguageTag, TagKey},
};
use endonym_grammar::record_jar::{FieldSpan, RecordSpan, parse_record_jar};
use libfuzzer_sys::fuzz_target;
use std::{error::Error, hint::black_box};

/// A language, an extended language after its prefix, and a grandfathered tag, which every loaded registry is consulted on.
const FIXED_TAGS: [LanguageTag<&str>; 3] = [endonym::tag!("en"), endonym::tag!("zh-yue-HK"), endonym::tag!("i-klingon")];

fuzz_target!(|text: &str| {
    check_record_jar(text);
    check_loading(text);
});

/// An accepted text reads back into records and fields found at their offsets, in order; a refusal points at a character boundary.
fn check_record_jar(text: &str) {
    let records = match parse_record_jar(text) {
        Ok(records) => records,
        Err(error) => {
            assert!(text.is_char_boundary(error.offset()), "{text:?}: {error}");
            return;
        }
    };
    let mut end = 0;
    for record in records {
        assert!(record.offset() >= end, "{text:?}: records out of order");
        assert_eq!(text.get(record.offset()..record.offset() + record.as_str().len()), Some(record.as_str()));
        end = record.offset() + record.as_str().len();
        check_fields(text, &record);
    }
    assert_eq!(end, text.len(), "{text:?}: the last record does not end the text");
}

/// The fields of `record` are found at their offsets, in order, and each body unfolds into lines without line ends.
fn check_fields(text: &str, record: &RecordSpan<'_>) {
    let mut previous = None;
    for field in record.fields() {
        assert!(previous.is_none_or(|offset| field.offset() > offset), "{text:?}: fields out of order");
        previous = Some(field.offset());
        assert_eq!(text.get(field.offset()..field.offset() + field.name().len()), Some(field.name()));
        let body = field.body();
        assert_eq!(text.get(body.offset()..body.offset() + body.as_str().len()), Some(body.as_str()));
        let unfolded = body.to_string();
        assert!(!unfolded.contains(['\n', '\r']), "{text:?}: {unfolded:?}");
        assert!(!unfolded.starts_with(' ') && !unfolded.ends_with(' '), "{text:?}: {unfolded:?}");
        check_values(&field);
    }
    assert!(previous.is_some(), "{text:?}: a record without fields");
}

/// A date and a range spell their body back.
fn check_values(field: &FieldSpan<'_>) {
    let body = field.body();
    if let Ok(date) = body.full_date() {
        assert_eq!(format!("{:04}-{:02}-{:02}", date.year(), date.month(), date.day()), body.as_str());
    }
    if let Some((first, last)) = body.value_range() {
        assert_eq!(format!("{first}..{last}"), body.as_str());
    }
}

/// A loaded registry finds every record by its subtags or tag and gives forms of tags; a refusal shows its causes.
fn check_loading(text: &str) {
    let registry = match OwnedRegistry::from_text(text) {
        Ok(registry) => registry,
        Err(error) => {
            let mut cause: Option<&dyn Error> = Some(&error);
            while let Some(current) = cause {
                assert_ne!(current.to_string(), "");
                cause = current.source();
            }
            return;
        }
    };
    check_lookups(&registry);
    if let Some(tag) = first_subtags_tag(&registry) {
        check_forms(&registry, &tag);
    }
    if let Some(tag) = first_extlang_tag(&registry) {
        check_forms(&registry, &tag);
    }
    if let Some(record) = registry.whole_tags().first() {
        check_forms(&registry, record.tag());
    }
    for tag in &FIXED_TAGS {
        check_forms(&registry, tag);
    }
}

/// Every record of `registry` is found by its subtags or tag.
fn check_lookups(registry: &OwnedRegistry) {
    for record in registry.languages() {
        assert_eq!(registry.language(record.subtags().first()), Some(record));
        assert_eq!(registry.language(record.subtags().last()), Some(record));
    }
    for record in registry.extlangs() {
        assert_eq!(registry.extlang(record.subtags().last()), Some(record));
    }
    for record in registry.scripts() {
        assert_eq!(registry.script(record.subtags().last()), Some(record));
    }
    for record in registry.regions() {
        assert_eq!(registry.region(record.subtags().last()), Some(record));
    }
    for record in registry.variants() {
        assert_eq!(registry.variant(record.subtags().last()), Some(record));
    }
    for record in registry.whole_tags() {
        assert_eq!(registry.whole_tag(TagKey::new(record.tag().as_str())), Some(record));
    }
}

/// The tag of the first language, script, region and variant subtags `registry` records, so a loaded chain of preferred values starts from it; `None` without a language record.
fn first_subtags_tag(registry: &OwnedRegistry) -> Option<LanguageTag> {
    let language = registry.languages().first()?;
    TagParts::builder()
        .language(language.subtags().first())
        .maybe_script(registry.scripts().first().map(|record| record.subtags().first()))
        .maybe_region(registry.regions().first().map(|record| record.subtags().first()))
        .variants(
            registry
                .variants()
                .first()
                .map(|record| record.subtags().first())
                .into_iter()
                .collect::<Vec<_>>(),
        )
        .build()
        .to_tag()
        .ok()
}

/// The tag of the first extended language subtag `registry` records, after the language of its prefix, which canonical form replaces with the extended language's preferred value; `None` without an extended language record.
fn first_extlang_tag(registry: &OwnedRegistry) -> Option<LanguageTag> {
    let extlang = registry.extlangs().first()?;
    TagParts::builder()
        .language(extlang.prefix().language()?)
        .extlang(extlang.subtags().first())
        .build()
        .to_tag()
        .ok()
}

/// Validity, advice and the extlang form of `tag` against `registry` run without a panic, and its canonical form is its own canonical form.
fn check_forms<S: AsRef<str>>(registry: &OwnedRegistry, tag: &LanguageTag<S>) {
    black_box((validate(registry, tag).err(), advise(registry, tag).ok(), extlang_form(registry, tag).ok()));
    if let Ok(canonical) = canonical_form(registry, tag) {
        let again = canonical_form(registry, &canonical);
        assert_eq!(again.as_ref().map(LanguageTag::as_str), Ok(canonical.as_str()), "{}", tag.as_str());
    }
}
