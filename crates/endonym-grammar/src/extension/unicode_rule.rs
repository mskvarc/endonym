//! The entry point that finds and reads the `-u-` extension of RFC 6067, with the grammar of Unicode Technical Standard #35 section 3.2, and the validator of its keys.

use crate::{
    Input,
    extension::{
        UnicodeExtensionSpan,
        UnicodeParseError,
        UnicodeParseErrorKind,
        extension_subtag_rule::{key_subtag, value_subtag},
        keyword_split::keyword,
        unicode_diagnosis::diagnose,
    },
    subtag::{
        subtag_failure::SubtagFailure,
        subtag_rule::{end_of_subtags, separator},
    },
    tag::{ExtensionSpan, ExtensionSplit},
};
use winnow::{
    Parser,
    combinator::{preceded, repeat},
};

/// The singleton RFC 6067 registers for the Unicode locale extension.
const UNICODE_SINGLETON: char = 'u';

/// Finds the first `-u-` extension among `extensions` and reads it with the grammar of RFC 6067 section 2.1 and Unicode Technical Standard #35 section 3.2. The extension holds attributes of three to eight letters and digits, then keywords, each a key (`alphanum alpha`) and the type subtags after it.
///
/// A later `-u-` extension, which RFC 5646 section 2.2.6 does not allow, is not read. A repeated attribute or key is well-formed; RFC 6067 section 2.1 gives meaning to its first occurrence.
///
/// ```
/// use endonym_grammar::{
///     extension::parse_unicode_extension,
///     tag::{ExtensionSplit, parse_language_tag},
/// };
///
/// let tag = "de-CH-u-ca-gregory";
/// let span = parse_unicode_extension(ExtensionSplit::new(tag, &parse_language_tag(tag)?))?;
/// assert_eq!(span.map(|span| span.as_str()), Some("u-ca-gregory"));
/// let tag = "en-a-myext";
/// assert_eq!(
///     parse_unicode_extension(ExtensionSplit::new(tag, &parse_language_tag(tag)?))?,
///     None
/// );
/// let tag = "en-u-c1-abc";
/// assert!(parse_unicode_extension(ExtensionSplit::new(tag, &parse_language_tag(tag)?)).is_err());
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// # Errors
///
/// A [`UnicodeParseError`] naming the first defect of the `-u-` extension, at its byte offset in the tag.
pub fn parse_unicode_extension(mut extensions: ExtensionSplit<'_>) -> Result<Option<UnicodeExtensionSpan<'_>>, UnicodeParseError> {
    extensions
        .find(|extension| extension.singleton().eq_ignore_ascii_case(&UNICODE_SINGLETON))
        .map(unicode_extension)
        .transpose()
}

/// Checks that `text` is one key of a `-u-` keyword, `alphanum alpha` (Unicode Technical Standard #35 section 3.2), in any case.
///
/// ```
/// use endonym_grammar::extension;
///
/// assert!(extension::key("ca").is_ok());
/// assert!(extension::key("c1").is_err());
/// assert!(extension::key("cal").is_err());
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// # Errors
///
/// A [`UnicodeParseError`] naming the first defect of `text` and its byte offset. Its kind is [`UnicodeParseErrorKind::InvalidKey`] for a well-formed subtag that is not a key, or for text after a key.
pub fn key(text: &str) -> Result<(), UnicodeParseError> {
    if text.is_empty() {
        return Err(UnicodeParseError::new(0, UnicodeParseErrorKind::Empty));
    }
    (key_subtag, end_of_subtags)
        .void()
        .parse_next(&mut Input::new(text))
        .map_err(|failure| diagnose(text, failure))
}

/// `extension`, a `-u-` extension, read; offsets of defects are moved from its subtags to its tag.
fn unicode_extension(extension: ExtensionSpan<'_>) -> Result<UnicodeExtensionSpan<'_>, UnicodeParseError> {
    let subtags = extension.subtags();
    unicode_extension_subtags
        .parse_next(&mut Input::new(subtags))
        .map(|(attributes, keywords)| UnicodeExtensionSpan::new(extension.as_str(), attributes, keywords))
        .map_err(|failure| diagnose(subtags, failure).after(extension.subtags_offset()))
}

/// `((sep keyword)+ | (sep uattribute)+ (sep ufield)*)` after the singleton, through the end of the input. Returns the text of the attributes and of the keywords.
///
/// The subtags of an extension are never empty, so taking no attributes and no keywords leaves a subtag the end fails at.
fn unicode_extension_subtags<'i>(input: &mut Input<'i>) -> Result<(&'i str, &'i str), SubtagFailure> {
    let attributes = repeat::<_, _, (), _, _>(0.., preceded(separator, value_subtag)).take().parse_next(input)?;
    let keywords = repeat::<_, _, (), _, _>(0.., keyword).take().parse_next(input)?;
    end_of_subtags(input)?;
    Ok((attributes, keywords))
}

#[cfg(test)]
mod tests {
    extern crate std;

    use crate::{
        extension::{UnicodeExtensionSpan, UnicodeParseError, UnicodeParseErrorKind, key, parse_unicode_extension},
        tag::{ExtensionSplit, parse_language_tag},
    };
    use std::{borrow::ToOwned, format, string::String};

    /// The `-u-` extension of the tag `en` followed by `extensions`, with error offsets counted in `extensions`.
    fn read(extensions: &str) -> Result<Option<(String, String)>, (usize, UnicodeParseErrorKind)> {
        let tag = format!("en{extensions}");
        let layout = parse_language_tag(&tag).expect("the extensions follow `en` in a well-formed tag");
        parse_unicode_extension(ExtensionSplit::new(&tag, &layout))
            .map(|span| span.map(|span: UnicodeExtensionSpan<'_>| (span.attributes().to_owned(), span.as_str().to_owned())))
            .map_err(|error: UnicodeParseError| (error.offset() - 2, error.kind()))
    }

    /// The reading [`read`] gives of an extension whose attributes, each led by `-`, are `attributes` and whose whole text is `text`.
    fn found(attributes: &str, text: &str) -> (String, String) {
        (attributes.to_owned(), text.to_owned())
    }

    #[test]
    fn attributes_come_before_the_keywords() {
        assert_eq!(read("-u-attr-co-phonebk"), Ok(Some(found("-attr", "u-attr-co-phonebk"))));
        assert_eq!(read("-u-foo-bar-nu-thai"), Ok(Some(found("-foo-bar", "u-foo-bar-nu-thai"))));
        assert_eq!(read("-u-islamcal"), Ok(Some(found("-islamcal", "u-islamcal"))));
        assert_eq!(read("-u-ca-gregory"), Ok(Some(found("", "u-ca-gregory"))));
    }

    #[test]
    fn the_first_u_extension_is_read_in_either_case() {
        assert_eq!(read("-a-bbb-U-ca-gregory-u-c1"), Ok(Some(found("", "U-ca-gregory"))));
    }

    #[test]
    fn extensions_without_a_u_extension_have_none() {
        assert_eq!(read("-a-bbb-t-it"), Ok(None));
        assert_eq!(read(""), Ok(None));
    }

    #[test]
    fn a_short_subtag_that_is_not_a_key_is_refused_where_it_starts() {
        assert_eq!(read("-u-c1-abc"), Err((3, UnicodeParseErrorKind::InvalidKey)));
        assert_eq!(read("-u-attr-ca-gregory-12"), Err((19, UnicodeParseErrorKind::InvalidKey)));
    }

    #[test]
    fn a_key_is_validated_alone_in_any_case() {
        assert_eq!(key("CA"), Ok(()));
        assert_eq!(key("5a"), Ok(()));
        for (text, offset) in [("c1", 0), ("cal", 0), ("c", 0), ("ca-gregory", 3)] {
            assert_eq!(key(text), Err(UnicodeParseError::new(offset, UnicodeParseErrorKind::InvalidKey)), "{text}");
        }
        assert_eq!(key(""), Err(UnicodeParseError::new(0, UnicodeParseErrorKind::Empty)));
        assert_eq!(key("c_"), Err(UnicodeParseError::new(1, UnicodeParseErrorKind::InvalidCharacter('_'))));
        assert_eq!(key("ca-"), Err(UnicodeParseError::new(3, UnicodeParseErrorKind::EmptySubtag)));
    }
}
