//! The entry point that finds and reads the `-t-` extension of RFC 6497, and the validator of its field separators.

use crate::{
    Input,
    extension::{
        SourceSpan,
        TransformedExtensionSpan,
        TransformedParseError,
        TransformedParseErrorKind,
        extension_subtag_rule::field_separator_subtag,
        field_separator_set::FieldSeparatorSet,
        field_split::field_subtags,
        transformed_diagnosis::{diagnose, diagnose_field_separator},
        transformed_failure::{TransformedCause, TransformedFailure},
    },
    subtag::{
        subtag_failure::SubtagFailure,
        subtag_rule::{end_of_subtags, language, region, script, separator, variant},
    },
    tag::{ExtensionSpan, ExtensionSplit, SubtagUniqueness},
};
use winnow::{
    Parser,
    combinator::{opt, preceded, repeat},
};

/// The singleton RFC 6497 registers for transformed content.
const TRANSFORMED_SINGLETON: char = 't';

/// Finds the first `-t-` extension among `extensions` and reads it with the grammar of RFC 6497 section 2.2. The extension holds an optional source language, then fields, each a separator (a letter and a digit) and at least one subtag of three to eight letters and digits.
///
/// The source language is a language subtag followed by an optional script, an optional region and variants, read by the productions of RFC 5646 section 2.1. An extended language subtag is refused there, because section 2.2 asks for a canonical tag and the canonical form of RFC 5646 section 4.5 holds none. Two fields with one separator are refused, as section 2.2 asks. The rule does not check whether the source is valid and canonical, nor the date subtags of section 2.5, because both need the registry. A later `-t-` extension, which RFC 5646 section 2.2.6 does not allow, is not read.
///
/// ```
/// use endonym_grammar::{
///     extension::parse_transformed_extension,
///     tag::{ExtensionSplit, parse_language_tag},
/// };
///
/// let tag = "ja-t-it";
/// let span = parse_transformed_extension(ExtensionSplit::new(tag, &parse_language_tag(tag)?))?;
/// assert_eq!(
///     span.and_then(|span| span.source())
///         .map(|source| source.as_str()),
///     Some("it")
/// );
/// let tag = "en-u-ca-gregory";
/// assert_eq!(
///     parse_transformed_extension(ExtensionSplit::new(tag, &parse_language_tag(tag)?))?,
///     None
/// );
/// let tag = "ja-t-m0";
/// assert!(
///     parse_transformed_extension(ExtensionSplit::new(tag, &parse_language_tag(tag)?)).is_err()
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// # Errors
///
/// A [`TransformedParseError`] naming the first defect of the `-t-` extension, at its byte offset in the tag.
pub fn parse_transformed_extension(mut extensions: ExtensionSplit<'_>) -> Result<Option<TransformedExtensionSpan<'_>>, TransformedParseError> {
    extensions
        .find(|extension| extension.singleton().eq_ignore_ascii_case(&TRANSFORMED_SINGLETON))
        .map(transformed_extension)
        .transpose()
}

/// Checks that `text` is one field separator of a `-t-` extension, `fsep = ALPHA DIGIT` (RFC 6497 section 2.2), in any case.
///
/// ```
/// use endonym_grammar::extension;
///
/// assert!(extension::field_separator("m0").is_ok());
/// assert!(extension::field_separator("0m").is_err());
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// # Errors
///
/// A [`TransformedParseError`] naming the first defect of `text` and its byte offset. Its kind is [`TransformedParseErrorKind::InvalidFieldSeparator`] for a well-formed subtag that is not a field separator, or for text after one.
pub fn field_separator(text: &str) -> Result<(), TransformedParseError> {
    if text.is_empty() {
        return Err(TransformedParseError::new(0, TransformedParseErrorKind::Empty));
    }
    (field_separator_subtag, end_of_subtags)
        .void()
        .parse_next(&mut Input::new(text))
        .map_err(|failure| diagnose_field_separator(text, failure))
}

/// `extension`, a `-t-` extension, read; offsets of defects are moved from its subtags to its tag.
fn transformed_extension(extension: ExtensionSpan<'_>) -> Result<TransformedExtensionSpan<'_>, TransformedParseError> {
    let subtags = extension.subtags();
    transformed_extension_subtags(&mut Input::new(subtags))
        .map(|(source, fields)| TransformedExtensionSpan::new(extension.as_str(), source, fields))
        .map_err(|failure| diagnose(subtags, failure).after(extension.subtags_offset()))
}

/// `(("-" lang *("-" field)) / 1*("-" field))` after the singleton, through the end of the input. Returns the source language and the text of the fields.
///
/// The subtags of an extension are never empty, so with no source language the first field is required.
fn transformed_extension_subtags<'i>(input: &mut Input<'i>) -> Result<(Option<SourceSpan<'i>>, &'i str), TransformedFailure> {
    let source = opt(preceded(separator, source_language)).parse_next(input)?;
    let fields = fields.take().parse_next(input)?;
    Ok((source, fields))
}

/// `lang = language ["-" script] ["-" region] *("-" variant)`, each subtag read by the production of RFC 5646 section 2.1 for its position.
fn source_language<'i>(input: &mut Input<'i>) -> Result<SourceSpan<'i>, SubtagFailure> {
    (
        language,
        opt(preceded(separator, script)),
        opt(preceded(separator, region)),
        repeat::<_, _, (), _, _>(0.., preceded(separator, variant)).take(),
    )
        .with_taken()
        .map(|((language, script, region, variants), text)| SourceSpan::new(text, language, script, region, variants))
        .parse_next(input)
}

/// `*("-" field)` through the end of the input, each separator once.
fn fields(input: &mut Input<'_>) -> Result<(), TransformedFailure> {
    let mut separators = FieldSeparatorSet::default();
    while !input.is_empty() {
        field(input, &mut separators)?;
    }
    Ok(())
}

/// `"-" field` with `field = fsep 1*("-" 3*8alphanum)`, whose separator `separators` does not hold yet.
fn field(input: &mut Input<'_>, separators: &mut FieldSeparatorSet) -> Result<(), TransformedFailure> {
    let (field_separator, span) = preceded(separator, field_separator_subtag.with_span()).parse_next(input)?;
    if separators.insert(field_separator) == SubtagUniqueness::Duplicated {
        return Err(TransformedFailure::new(span.start, TransformedCause::DuplicateFieldSeparator));
    }
    field_subtags
        .parse_next(input)
        .map_err(|failure: SubtagFailure| TransformedFailure::new(failure.offset(), TransformedCause::EmptyField { separator: span.start }))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    extern crate std;

    use crate::{
        extension::{TransformedParseError, TransformedParseErrorKind, field_separator, parse_transformed_extension},
        tag::{ExtensionSplit, parse_language_tag},
    };
    use std::{borrow::ToOwned, format, string::String};

    /// A `-t-` extension as its source language and its whole text; `None` when the tag has no such extension.
    type Read = Option<(Option<String>, String)>;

    /// The `-t-` extension of the tag `en` followed by `extensions`, with error offsets counted in `extensions`.
    fn read(extensions: &str) -> Result<Read, (usize, TransformedParseErrorKind)> {
        let tag = format!("en{extensions}");
        let layout = parse_language_tag(&tag).expect("the extensions follow `en` in a well-formed tag");
        parse_transformed_extension(ExtensionSplit::new(&tag, &layout))
            .map(|span| span.map(|span| (span.source().map(|source| source.as_str().to_owned()), span.as_str().to_owned())))
            .map_err(|error: TransformedParseError| (error.offset() - 2, error.kind()))
    }

    /// The reading [`read`] gives of an extension whose source language is `source`, `None` for fields only, and whose whole text is `text`.
    fn found(source: Option<&str>, text: &str) -> (Option<String>, String) {
        (source.map(str::to_owned), text.to_owned())
    }

    #[test]
    fn a_source_language_reads_its_script_region_and_variants() {
        assert_eq!(read("-t-und-latn"), Ok(Some(found(Some("und-latn"), "t-und-latn"))));
        assert_eq!(read("-t-en-gb-h0-hybrid"), Ok(Some(found(Some("en-gb"), "t-en-gb-h0-hybrid"))));
        assert_eq!(
            read("-t-de-latn-ch-1996-fonipa"),
            Ok(Some(found(Some("de-latn-ch-1996-fonipa"), "t-de-latn-ch-1996-fonipa")))
        );
    }

    #[test]
    fn fields_may_stand_without_a_source_language() {
        assert_eq!(read("-t-k0-chromeos"), Ok(Some(found(None, "t-k0-chromeos"))));
    }

    #[test]
    fn the_first_t_extension_is_read_in_either_case() {
        assert_eq!(read("-a-bbb-T-it-t-m0"), Ok(Some(found(Some("it"), "T-it"))));
    }

    #[test]
    fn extensions_without_a_t_extension_have_none() {
        assert_eq!(read("-u-ca-gregory"), Ok(None));
    }

    #[test]
    fn a_field_separator_needs_a_subtag_after_it() {
        assert_eq!(read("-t-m0"), Err((3, TransformedParseErrorKind::EmptyField)));
        assert_eq!(read("-t-it-m0-k0-chromeos"), Err((6, TransformedParseErrorKind::EmptyField)));
    }

    #[test]
    fn a_repeated_field_separator_is_refused_where_it_repeats() {
        assert_eq!(read("-t-it-m0-ungegn-M0-bgn"), Err((16, TransformedParseErrorKind::DuplicateFieldSeparator)));
    }

    #[test]
    fn a_subtag_after_the_source_that_is_not_a_field_separator_is_refused() {
        assert_eq!(read("-t-zh-yue"), Err((6, TransformedParseErrorKind::MisplacedSubtag)));
        assert_eq!(read("-t-it-1a"), Err((6, TransformedParseErrorKind::InvalidFieldSeparator)));
        assert_eq!(read("-t-123"), Err((3, TransformedParseErrorKind::MisplacedSubtag)));
        assert_eq!(read("-t-it-m0-ungegn-ab"), Err((16, TransformedParseErrorKind::InvalidFieldSeparator)));
    }

    #[test]
    fn a_field_separator_is_validated_alone_in_any_case() {
        assert_eq!(field_separator("M0"), Ok(()));
        for (text, offset) in [("0m", 0), ("mm", 0), ("m00", 0), ("m0-abc", 3)] {
            assert_eq!(
                field_separator(text),
                Err(TransformedParseError::new(offset, TransformedParseErrorKind::InvalidFieldSeparator)),
                "{text}"
            );
        }
        assert_eq!(field_separator(""), Err(TransformedParseError::new(0, TransformedParseErrorKind::Empty)));
        assert_eq!(
            field_separator("abcdefghi"),
            Err(TransformedParseError::new(0, TransformedParseErrorKind::SubtagTooLong))
        );
    }
}
