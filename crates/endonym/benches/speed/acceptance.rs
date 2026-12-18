//! Which tags of each input every crate accepts. A crate that refuses a tag does less work on it, so the counts read beside the timings.

use crate::{extension_tags::EXTENSION_TAGS, registry_corpus::registry_corpus, rfc_examples::RFC_5646_EXAMPLES};
use endonym_grammar::tag::parse_language_tag;
use langtag::LangTag;
use language_tags::LanguageTag as LanguageTagsTag;
use oxilangtag::LanguageTag as OxiLanguageTag;
use std::hint::black_box;

/// Prints, for each input, how many tags every crate accepts and which ones it refuses.
pub(crate) fn report() {
    let registry = registry_corpus();
    let registry: Vec<&str> = registry.iter().map(String::as_str).collect();
    for (input, corpus) in [
        ("registry corpus", registry.as_slice()),
        ("RFC 5646 examples", RFC_5646_EXAMPLES.as_slice()),
        ("extension tags", EXTENSION_TAGS.as_slice()),
    ] {
        println!("{input}: {} tags", corpus.len());
        report_crate("endonym", corpus, |text| parse_language_tag(text).is_ok());
        report_crate("oxilangtag", corpus, |text| OxiLanguageTag::parse(text).is_ok());
        report_crate("langtag", corpus, |text| LangTag::new(text).is_ok());
        report_crate("language-tags", corpus, |text| LanguageTagsTag::parse(text).is_ok());
    }
}

/// Prints how many tags of `corpus` the crate `name` accepts, and the ones it refuses.
fn report_crate(name: &str, corpus: &[&str], parses: impl Fn(&str) -> bool) {
    let refused: Vec<&str> = corpus.iter().copied().filter(|text| !parses(text)).collect();
    println!("  {name} accepts {}, refuses [{}]", corpus.len() - refused.len(), refused.join(", "));
}

/// How many tags of `corpus` `parses` accepts, each text passed through [`black_box`] so the parse cannot be hoisted out of a measurement.
pub(crate) fn accepted(corpus: &[&str], parses: impl Fn(&str) -> bool) -> usize {
    corpus.iter().filter(|text| parses(black_box(text))).count()
}
