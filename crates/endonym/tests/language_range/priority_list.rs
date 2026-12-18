//! A language priority list and the tags it is matched against, the two inputs of matching (RFC 4647 section 3), each parsed from text.

use endonym::{range::BasicRange, tag::LanguageTag};

/// The tags `texts` spell, in their order, as the set of tags a priority list is matched against.
pub(crate) fn tags(texts: &[&str]) -> anyhow::Result<Vec<LanguageTag>> {
    Ok(texts.iter().map(|text| text.parse()).collect::<Result<_, _>>()?)
}

/// The language priority list `texts` spell (RFC 4647 section 2.3), the most preferred range first.
pub(crate) fn ranges(texts: &[&str]) -> anyhow::Result<Vec<BasicRange>> {
    Ok(texts.iter().map(|text| text.parse()).collect::<Result<_, _>>()?)
}
