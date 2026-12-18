//! The keywords of a `-u-` extension, read one at a time.

use crate::{
    Input,
    extension::extension_subtag_rule::{key_subtag, value_subtag},
    subtag::{subtag_failure::SubtagFailure, subtag_rule::separator},
};
use core::iter::FusedIterator;
use winnow::{
    Parser,
    combinator::{preceded, repeat},
};

/// The keywords of a `-u-` extension in written order, from [`UnicodeExtensionSpan::keywords`](crate::extension::UnicodeExtensionSpan::keywords).
///
/// Each keyword is a key and the type subtags after it (`ufield = ukey (sep uvalue)?`, Unicode Technical Standard #35 section 3.2).
#[derive(Debug, Clone)]
pub struct KeywordSplit<'a> {
    /// The text after the keywords read so far; `None` once a text that is not a keyword stopped the iterator.
    input: Option<Input<'a>>,
}

/// One keyword of a `-u-` extension as [`KeywordSplit`] reads it, with its key and its type subtags (`ufield`, Unicode Technical Standard #35 section 3.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct KeywordSpan<'a> {
    /// The keyword from its key through its last type subtag, as written.
    text: &'a str,
    /// The key, as written.
    key: &'a str,
    /// The type subtags, each led by `-`.
    types: &'a str,
}

impl<'a> KeywordSplit<'a> {
    /// The keywords in `keywords`, each subtag led by `-`.
    pub(crate) fn new(keywords: &'a str) -> KeywordSplit<'a> {
        KeywordSplit {
            input: Some(Input::new(keywords)),
        }
    }
}

impl<'a> Iterator for KeywordSplit<'a> {
    type Item = KeywordSpan<'a>;

    fn next(&mut self) -> Option<KeywordSpan<'a>> {
        let span = keyword.parse_next(self.input.as_mut()?).ok();
        if span.is_none() {
            self.input = None;
        }
        span
    }
}

impl FusedIterator for KeywordSplit<'_> {}

impl<'a> KeywordSpan<'a> {
    /// The keyword from its key through its last type subtag, as written, such as `ca-islamic-civil`.
    #[must_use]
    pub const fn as_str(&self) -> &'a str {
        self.text
    }

    /// The key, as written, such as `ca`.
    #[must_use]
    pub const fn key(&self) -> &'a str {
        self.key
    }

    /// The type subtags, each led by `-`, such as `-islamic-civil`; empty for a key without a type.
    #[must_use]
    pub const fn types(&self) -> &'a str {
        self.types
    }
}

/// `sep ufield`, with `ufield = ukey (sep uvalue)?` and `uvalue = alphanum{3,8} (sep alphanum{3,8})*`, which reads a key and the type subtags after it.
pub(crate) fn keyword<'i>(input: &mut Input<'i>) -> Result<KeywordSpan<'i>, SubtagFailure> {
    preceded(
        separator,
        (key_subtag, repeat::<_, _, (), _, _>(0.., preceded(separator, value_subtag)).take()).with_taken(),
    )
    .map(|((key, types), text)| KeywordSpan { text, key, types })
    .parse_next(input)
}

#[cfg(test)]
mod tests {
    extern crate std;

    use crate::extension::{KeywordSpan, KeywordSplit};
    use std::vec::Vec;

    /// Each keyword of `keywords` as its key and its type subtags, each subtag led by `-`, in written order.
    fn read(keywords: &str) -> Vec<(&str, &str)> {
        KeywordSplit::new(keywords)
            .map(|keyword: KeywordSpan<'_>| (keyword.key(), keyword.types()))
            .collect()
    }

    #[test]
    fn each_keyword_is_a_key_and_the_type_subtags_up_to_the_next_key() {
        assert_eq!(
            read("-ca-islamic-civil-kn-CO-Phonebk"),
            [("ca", "-islamic-civil"), ("kn", ""), ("CO", "-Phonebk")]
        );
    }

    #[test]
    fn a_repeated_key_is_read_again() {
        assert_eq!(read("-ca-gregory-ca-buddhist"), [("ca", "-gregory"), ("ca", "-buddhist")]);
    }

    #[test]
    fn reading_stops_at_the_first_text_that_is_not_a_keyword_and_stays_stopped() {
        let mut keywords = KeywordSplit::new("-ca-gregory-c1-abc-nu-thai");
        assert_eq!(keywords.next().map(|keyword| keyword.key()), Some("ca"));
        assert_eq!(keywords.next(), None);
        assert_eq!(keywords.next(), None);
    }

    #[test]
    fn an_empty_span_has_no_keywords() {
        assert_eq!(read(""), []);
    }
}
