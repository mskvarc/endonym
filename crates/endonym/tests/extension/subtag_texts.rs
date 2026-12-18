//! Subtags written as owned texts, the shape in which a test compares the typed values an extension reads back.

/// Each of `texts` as an owned string, in order.
pub(crate) fn owned(texts: &[&str]) -> Vec<String> {
    texts.iter().map(ToString::to_string).collect()
}
