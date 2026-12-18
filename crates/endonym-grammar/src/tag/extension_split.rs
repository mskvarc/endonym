//! The extensions of a normal tag, read one at a time from the span its layout locates.

use crate::{
    Input,
    subtag::subtag_rule::{extension_subtag, separator, singleton},
    tag::Layout,
};
use core::iter::FusedIterator;
use winnow::{
    Parser,
    combinator::{preceded, repeat},
};

/// The extensions of a normal tag in written order, read from the span [`Layout::extensions`] locates.
///
/// Each extension is `singleton 1*("-" (2*8alphanum))` (RFC 5646 section 2.1).
///
/// ```
/// use endonym_grammar::tag::{ExtensionSplit, parse_language_tag};
///
/// let tag = "en-a-myext-B-another-one";
/// let layout = parse_language_tag(tag)?;
/// let mut extensions = ExtensionSplit::new(tag, &layout);
/// let first = extensions.next();
/// assert_eq!(
///     first.map(|extension| (extension.singleton(), extension.as_str())),
///     Some(('a', "a-myext"))
/// );
/// let second = extensions.next();
/// assert_eq!(
///     second.map(|extension| extension.subtags()),
///     Some("-another-one")
/// );
/// assert!(extensions.next().is_none());
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone)]
pub struct ExtensionSplit<'a> {
    /// The text after the extensions read so far; `None` once a text that is not an extension stopped the iterator.
    input: Option<Input<'a>>,
    /// Byte offset of the span in its tag.
    offset: usize,
}

/// One extension as [`ExtensionSplit`] reads it, with its singleton, its text and the text of its subtags (`extension`, RFC 5646 section 2.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExtensionSpan<'a> {
    /// The singleton, as written.
    singleton: char,
    /// The extension from its singleton through its last subtag.
    text: &'a str,
    /// The subtags after the singleton, each led by `-`.
    subtags: &'a str,
    /// Byte offset of the singleton in the tag.
    offset: usize,
}

impl<'a> ExtensionSplit<'a> {
    /// The extensions of `tag`, located by `layout`, the layout [`parse_language_tag`](crate::tag::parse_language_tag) returned for it.
    ///
    /// A private use or grandfathered tag has none. Each extension knows its offset in `tag`, from which the parsers of the `-u-` and `-t-` extensions in [`extension`](crate::extension) count the offsets they report. Given a layout that is not the tag's, the split yields what reads as extensions at the span the layout locates, and then stops.
    #[must_use]
    pub fn new(tag: &'a str, layout: &Layout) -> ExtensionSplit<'a> {
        let span = layout.extensions();
        let offset = span.start;
        ExtensionSplit {
            input: tag.get(span).map(Input::new),
            offset,
        }
    }
}

impl<'a> Iterator for ExtensionSplit<'a> {
    type Item = ExtensionSpan<'a>;

    fn next(&mut self) -> Option<ExtensionSpan<'a>> {
        let span = extension.parse_next(self.input.as_mut()?).ok().map(|span| ExtensionSpan {
            offset: span.offset.saturating_add(self.offset),
            ..span
        });
        if span.is_none() {
            self.input = None;
        }
        span
    }
}

impl FusedIterator for ExtensionSplit<'_> {}

impl<'a> ExtensionSpan<'a> {
    /// The singleton as written, an ASCII letter other than `x` or an ASCII digit.
    #[must_use]
    pub const fn singleton(&self) -> char {
        self.singleton
    }

    /// The extension from its singleton through its last subtag, as written, such as `u-ca-gregory`.
    #[must_use]
    pub const fn as_str(&self) -> &'a str {
        self.text
    }

    /// The subtags after the singleton, each led by `-`, such as `-ca-gregory`; never empty.
    #[must_use]
    pub const fn subtags(&self) -> &'a str {
        self.subtags
    }

    /// Byte offset of the singleton in the tag.
    #[must_use]
    pub const fn offset(&self) -> usize {
        self.offset
    }

    /// Byte offset in the tag of the first `-` of [`ExtensionSpan::subtags`], from which the extension parsers count.
    pub(crate) const fn subtags_offset(&self) -> usize {
        self.offset.saturating_add(self.singleton.len_utf8())
    }
}

/// `"-" extension` with `extension = singleton 1*("-" (2*8alphanum))`, its offset counted in the span the split reads.
///
/// The split stops at a text that is not an extension without saying why, so the failure records nothing.
fn extension<'i>(input: &mut Input<'i>) -> Result<ExtensionSpan<'i>, ()> {
    preceded(
        separator,
        (
            singleton.with_span(),
            repeat::<_, _, (), _, _>(1.., preceded(separator, extension_subtag)).take(),
        )
            .with_taken(),
    )
    .map(|(((singleton, span), subtags), text)| ExtensionSpan {
        singleton,
        text,
        subtags,
        offset: span.start,
    })
    .parse_next(input)
}

#[cfg(test)]
mod tests {
    extern crate std;

    use crate::tag::{ExtensionSpan, ExtensionSplit, ParseError, parse_language_tag};
    use std::vec::Vec;

    /// The extensions of `tag`, each as its singleton, its text and its subtags.
    fn read(tag: &str) -> Result<Vec<(char, &str, &str)>, ParseError> {
        let layout = parse_language_tag(tag)?;
        Ok(ExtensionSplit::new(tag, &layout)
            .map(|extension: ExtensionSpan<'_>| (extension.singleton(), extension.as_str(), extension.subtags()))
            .collect())
    }

    #[test]
    fn extensions_are_read_in_written_order_with_their_subtags() -> Result<(), ParseError> {
        assert_eq!(
            read("en-a-myext-b-another-one")?,
            [('a', "a-myext", "-myext"), ('b', "b-another-one", "-another-one")]
        );
        Ok(())
    }

    #[test]
    fn the_singleton_and_the_text_keep_their_case() -> Result<(), ParseError> {
        assert_eq!(read("en-U-CA-Gregory")?, [('U', "U-CA-Gregory", "-CA-Gregory")]);
        Ok(())
    }

    #[test]
    fn a_tag_without_extensions_has_none() -> Result<(), ParseError> {
        assert_eq!(read("en-US")?, []);
        assert_eq!(read("x-a-bb")?, []);
        assert_eq!(read("i-klingon")?, []);
        Ok(())
    }

    #[test]
    fn the_private_use_section_is_not_an_extension() -> Result<(), ParseError> {
        assert_eq!(read("en-a-bb-x-priv-c-dd")?, [('a', "a-bb", "-bb")]);
        Ok(())
    }

    #[test]
    fn each_extension_knows_where_its_subtags_start_in_the_tag() -> Result<(), ParseError> {
        let tag = "de-CH-a-bb-u-ca";
        let layout = parse_language_tag(tag)?;
        let offsets: Vec<usize> = ExtensionSplit::new(tag, &layout).map(|extension| extension.subtags_offset()).collect();
        assert_eq!(offsets, [7, 12]);
        Ok(())
    }

    #[test]
    fn a_layout_whose_span_is_not_in_the_text_has_no_extensions() -> Result<(), ParseError> {
        let layout = parse_language_tag("en-a-bb-c-dd")?;
        assert_eq!(ExtensionSplit::new("en", &layout).next(), None);
        Ok(())
    }
}
