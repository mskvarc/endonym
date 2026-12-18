//! The free text of a record, its `Description` and `Comments` fields, kept with the `registry-descriptions` feature.

#[cfg(feature = "registry-descriptions")]
use crate::registry::FieldName;
use crate::registry::record_reader::RecordReader;
#[cfg(feature = "registry-descriptions")]
use alloc::{
    borrow::Cow,
    string::{String, ToString},
};
#[cfg(feature = "registry-descriptions")]
use core::{iter::FusedIterator, str::SplitTerminator};
#[cfg(feature = "registry-descriptions")]
use endonym_grammar::record_jar::FieldBody;

/// The line feed that ends each text of a record in its storage, a character no unfolded field body holds.
#[cfg(feature = "registry-descriptions")]
const TEXT_END: char = '\n';

/// The `Description` and `Comments` fields of a record, each unfolded and followed by a line feed; empty of both without the `registry-descriptions` feature.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct RecordText {
    /// Each `Description` body unfolded and followed by a line feed, in registry order, borrowed from a bundled table and owned when loaded.
    #[cfg(feature = "registry-descriptions")]
    descriptions: Cow<'static, str>,
    /// Each `Comments` body unfolded and followed by a line feed, in registry order; empty when the record has none.
    #[cfg(feature = "registry-descriptions")]
    comments: Cow<'static, str>,
}

/// The texts of the fields of one name a record may repeat, `Description` (RFC 5646 section 3.1.5) or `Comments` (RFC 5646 section 3.1.12), each unfolded, in registry order.
///
/// ```
/// use endonym::registry::{BundledRegistry, SubtagRegistry};
///
/// let registry = BundledRegistry;
/// let record = registry
///     .language("ia".parse()?)
///     .ok_or_else(|| anyhow::anyhow!("ia is a registered language"))?;
/// let descriptions: Vec<&str> = record.descriptions().collect();
/// assert_eq!(
///     descriptions,
///     [
///         "Interlingua (IALA)",
///         "Interlingua (International Auxiliary Language Association)"
///     ]
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[cfg(feature = "registry-descriptions")]
#[derive(Debug, Clone)]
pub struct TextFields<'a> {
    /// The text of each field still to come, split at the line feed that ends it.
    texts: SplitTerminator<'a, char>,
}

impl RecordText {
    /// The texts `descriptions` and `comments` of a table row, each body followed by a line feed.
    #[cfg(all(feature = "bundled-registry", feature = "registry-descriptions"))]
    pub(crate) const fn from_row(descriptions: &'static str, comments: &'static str) -> RecordText {
        RecordText {
            descriptions: Cow::Borrowed(descriptions),
            comments: Cow::Borrowed(comments),
        }
    }

    /// No text. Without the `registry-descriptions` feature a table row's texts are left out, so neither the binary nor memory holds them.
    #[cfg(all(feature = "bundled-registry", not(feature = "registry-descriptions")))]
    pub(crate) const fn from_row(_: &'static str, _: &'static str) -> RecordText {
        RecordText {}
    }

    /// The `Description` and `Comments` fields of the record `reader` reads.
    #[cfg(feature = "registry-descriptions")]
    pub(crate) fn read(reader: &RecordReader<'_>) -> RecordText {
        RecordText {
            descriptions: Cow::Owned(joined(reader.bodies(FieldName::Description))),
            comments: Cow::Owned(joined(reader.bodies(FieldName::Comments))),
        }
    }

    /// No text, because without the `registry-descriptions` feature a record keeps none.
    #[cfg(not(feature = "registry-descriptions"))]
    pub(crate) const fn read(_: &RecordReader<'_>) -> RecordText {
        RecordText {}
    }

    /// The text of each `Description` field, unfolded, in registry order; at least one for a record the registry loaded.
    #[cfg(feature = "registry-descriptions")]
    pub(crate) fn descriptions(&self) -> TextFields<'_> {
        TextFields::new(&self.descriptions)
    }

    /// The text of each `Comments` field, unfolded, in registry order; none when the record has no such field.
    #[cfg(feature = "registry-descriptions")]
    pub(crate) fn comments(&self) -> TextFields<'_> {
        TextFields::new(&self.comments)
    }
}

/// Each of `bodies` unfolded and followed by a line feed.
#[cfg(feature = "registry-descriptions")]
fn joined<'a>(bodies: impl Iterator<Item = FieldBody<'a>>) -> String {
    let mut text = String::new();
    for body in bodies {
        text.push_str(&body.to_string());
        text.push(TEXT_END);
    }
    text
}

#[cfg(feature = "registry-descriptions")]
impl<'a> TextFields<'a> {
    /// The texts of `stored`, each followed by a line feed.
    fn new(stored: &'a str) -> TextFields<'a> {
        TextFields {
            texts: stored.split_terminator(TEXT_END),
        }
    }
}

#[cfg(feature = "registry-descriptions")]
impl<'a> Iterator for TextFields<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        self.texts.next()
    }
}

#[cfg(feature = "registry-descriptions")]
impl DoubleEndedIterator for TextFields<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.texts.next_back()
    }
}

#[cfg(feature = "registry-descriptions")]
impl FusedIterator for TextFields<'_> {}

#[cfg(all(test, feature = "bundled-registry", feature = "registry-descriptions"))]
mod tests {
    use crate::registry::record_text::RecordText;
    use alloc::vec::Vec;

    #[test]
    fn each_text_ends_with_a_line_feed_and_an_empty_one_counts() {
        let text = RecordText::from_row("Interlingua (IALA)\nInterlingua\n", "\n");
        assert_eq!(text.descriptions().collect::<Vec<_>>(), ["Interlingua (IALA)", "Interlingua"]);
        assert_eq!(text.comments().collect::<Vec<_>>(), [""]);
        assert_eq!(RecordText::from_row("", "").comments().count(), 0);
    }
}
