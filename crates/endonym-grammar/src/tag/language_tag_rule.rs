//! The `Language-Tag` production of RFC 5646 section 2.1 and the entry point that parses a whole tag with it.

use crate::{
    Input,
    subtag::subtag_rule::{
        extension_subtag,
        extlang,
        longer_language,
        private_use_singleton,
        private_use_subtag,
        region,
        script,
        separator,
        shortest_language,
        singleton,
        variant,
    },
    tag::{
        Expected,
        Grandfathered,
        Layout,
        MAX_LENGTH,
        ParseError,
        ParseErrorKind,
        SubtagUniqueness,
        diagnosis::diagnose,
        failure::{Cause, Failure, Farthest, TagFailure},
        layout::ComponentEnds,
        uniqueness::{SingletonSet, VariantSet},
    },
};
use winnow::{
    Parser,
    combinator::{alt, eof, peek, preceded},
    stream::Location,
    token::rest,
};

/// How many extended language subtags the `extlang` production has room for. RFC 5646 section 2.2.2 rule 4 reserves the second and the third permanently.
const EXTLANG_SLOTS: usize = 3;

/// Parses `text` as a language tag, accepting exactly the well-formed tags of RFC 5646 section 2.2.9 in any case.
///
/// A tag that repeats a variant or a singleton is well-formed and accepted; [`Layout::uniqueness`] reports the repeat. So is a tag with a second or third extended language subtag, which RFC 5646 section 2.2.2 reserves.
///
/// ```
/// use endonym_grammar::tag::{TagKind, parse_language_tag};
///
/// let text = "sl-IT-rozaj";
/// let layout = parse_language_tag(text)?;
/// assert_eq!(layout.kind(), TagKind::Normal);
/// assert_eq!(text.get(layout.region()), Some("-IT"));
/// assert_eq!(text.get(layout.variants()), Some("-rozaj"));
/// assert!(parse_language_tag("en_US").is_err());
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// # Errors
///
/// A [`ParseError`] naming the first defect of `text` and its byte offset when `text` is not a well-formed tag, and [`ParseErrorKind::TooLong`] when it is longer than [`MAX_LENGTH`] bytes.
pub fn parse_language_tag(text: &str) -> Result<Layout, ParseError> {
    if text.is_empty() {
        return Err(ParseError::new(0, ParseErrorKind::Empty));
    }
    if text.len() > MAX_LENGTH {
        return Err(ParseError::new(MAX_LENGTH, ParseErrorKind::TooLong));
    }
    language_tag::<()>.parse_next(&mut Input::new(text)).or_else(|()| refusal(text))
}

/// Why `text`, which a reading that records nothing refused, is not a well-formed tag. A second reading records where and why it stopped.
///
/// Kept out of line, so a well-formed tag does not pay for the larger reading.
#[cold]
fn refusal(text: &str) -> Result<Layout, ParseError> {
    language_tag::<Failure>
        .parse_next(&mut Input::new(text))
        .map_err(|failure| diagnose(text, failure))
}

/// `Language-Tag = langtag / privateuse / grandfathered`, through the end of the input.
///
/// The grandfathered tags come first, because the regular ones also match `langtag` and RFC 5646 section 2.2.8 gives each its own meaning as a whole.
fn language_tag<'i, E: TagFailure<'i>>(input: &mut Input<'i>) -> Result<Layout, E> {
    alt((grandfathered, private_use_tag, normal_tag)).parse_next(input)
}

/// `grandfathered`, the whole input compared case-insensitively with the 26 registered spellings.
fn grandfathered<'i, E: TagFailure<'i>>(input: &mut Input<'i>) -> Result<Layout, E> {
    rest.verify_map(Grandfathered::find).map(Layout::grandfathered).parse_next(input)
}

/// `privateuse` as a whole tag.
fn private_use_tag<'i, E: TagFailure<'i>>(input: &mut Input<'i>) -> Result<Layout, E> {
    let mut farthest = Farthest::new();
    let singleton = input.current_token_start();
    private_use_singleton.context(Expected::PrivateUse).parse_next(input)?;
    subtags_after_singleton(
        input,
        &mut farthest,
        private_use_subtag.context(Expected::PrivateUseSubtag),
        Cause::EmptyPrivateUse { singleton },
    )?;
    end(input, farthest)?;
    Ok(Layout::private_use())
}

/// `langtag`, recording where each component ends and whether a variant or a singleton repeats.
fn normal_tag<'i, E: TagFailure<'i>>(input: &mut Input<'i>) -> Result<Layout, E> {
    let mut farthest = Farthest::new();
    let language = language(input, &mut farthest)?;
    let extlangs = component_end(input)?;
    // A bare language, the most common tag, skips every optional part after it.
    if input.is_empty() {
        return Ok(Layout::normal(ComponentEnds::of_language(language, extlangs), SubtagUniqueness::Unique));
    }
    farthest.attempt(input, preceded(separator, script.context(Expected::Script)));
    let script = component_end(input)?;
    farthest.attempt(input, preceded(separator, region.context(Expected::Region)));
    let region = component_end(input)?;
    let mut seen_variants = VariantSet::new();
    let variant_span = farthest.repeat(
        input,
        preceded(separator, variant.context(Expected::Variant)).map(|text| seen_variants.insert(text)),
    )?;
    let variants = component_end(input)?;
    let singletons_unique = extensions(input, &mut farthest)?;
    let extensions = component_end(input)?;
    if let Some(singleton) = farthest.attempt(input, preceded(separator, private_use_singleton.context(Expected::PrivateUse).span())) {
        subtags_after_singleton(
            input,
            &mut farthest,
            private_use_subtag.context(Expected::PrivateUseSubtag),
            Cause::EmptyPrivateUse { singleton: singleton.start },
        )?;
    }
    end(input, farthest)?;
    // A run of more than eight variants is checked over its whole span, so only once the tag is known to be well-formed.
    let variants_unique = seen_variants.uniqueness(variant_span);
    let ends = ComponentEnds {
        language,
        extlangs,
        script,
        region,
        variants,
        extensions,
    };
    Ok(Layout::normal(ends, variants_unique.and(singletons_unique)))
}

/// `language = 2*3ALPHA ["-" extlang] / 4ALPHA / 5*8ALPHA`; returns where the primary language subtag ends.
fn language<'i, E: TagFailure<'i>>(input: &mut Input<'i>, farthest: &mut Farthest<E>) -> Result<u16, E> {
    alt((
        |input: &mut Input<'i>| {
            shortest_language.context(Expected::Language).parse_next(input)?;
            let primary = component_end(input)?;
            extlangs(input, farthest)?;
            Ok(primary)
        },
        |input: &mut Input<'i>| {
            longer_language.context(Expected::Language).parse_next(input)?;
            component_end(input)
        },
    ))
    .parse_next(input)
}

/// `extlang = 3ALPHA *2("-" 3ALPHA)`, optional after a primary language of two or three letters.
///
/// A fourth `3ALPHA` subtag fits no later production, so it is reported as one extended language subtag too many rather than as misplaced.
fn extlangs<'i, E: TagFailure<'i>>(input: &mut Input<'i>, farthest: &mut Farthest<E>) -> Result<(), E> {
    for _ in 0..EXTLANG_SLOTS {
        if farthest.attempt(input, preceded(separator, extlang.context(Expected::Extlang))).is_none() {
            return Ok(());
        }
    }
    match peek(preceded(separator, extlang.span())).parse_next(input) {
        Ok(fourth) => Err(E::defect(fourth.start, Cause::TooManyExtlangs)),
        Err(()) => Ok(()),
    }
}

/// `*("-" extension)` with `extension = singleton 1*("-" (2*8alphanum))`; reports whether a singleton repeats.
#[inline]
fn extensions<'i, E: TagFailure<'i>>(input: &mut Input<'i>, farthest: &mut Farthest<E>) -> Result<SubtagUniqueness, E> {
    let mut singletons = SingletonSet::default();
    let mut uniqueness = SubtagUniqueness::Unique;
    while let Some((character, span)) = farthest.attempt(input, preceded(separator, singleton.context(Expected::Singleton).with_span())) {
        uniqueness = uniqueness.and(singletons.insert(character));
        subtags_after_singleton(
            input,
            farthest,
            extension_subtag.context(Expected::ExtensionSubtag),
            Cause::EmptyExtension { singleton: span.start },
        )?;
    }
    Ok(uniqueness)
}

/// `1*("-" subtag)` after the singleton of an extension or private use section; `empty` is the cause when no subtag follows.
///
/// The singleton fits no other production, so a missing first subtag fails the tag rather than ending the section.
fn subtags_after_singleton<'i, O, E: TagFailure<'i>>(
    input: &mut Input<'i>,
    farthest: &mut Farthest<E>,
    mut subtag: impl Parser<Input<'i>, O, E>,
    empty: Cause,
) -> Result<(), E> {
    preceded(separator, subtag.by_ref())
        .parse_next(input)
        .map_err(|stop: E| farthest.or(stop.with_cause(empty)))?;
    farthest.repeat(input, preceded(separator, subtag))?;
    Ok(())
}

/// The end of the input.
///
/// When more input follows, the failure is the farthest of `farthest` and the end itself. A whole subtag is always followed by `-` or the end, so what follows here is `-` and the end is expected where the next subtag starts, one byte on, beside whatever the optional parts before it expected there.
pub(crate) fn end<'i, E: TagFailure<'i>>(input: &mut Input<'i>, farthest: Farthest<E>) -> Result<(), E> {
    eof.void()
        .parse_next(input)
        .map_err(|_: E| farthest.or(E::defect(input.current_token_start() + 1, Cause::expected(Expected::End))))
}

/// The current offset, as the end of the component just parsed.
fn component_end<'i, E: TagFailure<'i>>(input: &Input<'i>) -> Result<u16, E> {
    let offset = input.current_token_start();
    u16::try_from(offset).map_err(|_| E::defect(offset, Cause::TooLong))
}

#[cfg(test)]
mod tests {
    extern crate std;

    use crate::{
        Input,
        tag::{Layout, MAX_LENGTH, SubtagUniqueness, failure::Failure, language_tag_rule::language_tag},
    };
    use proptest::{collection::vec, prelude::*, sample::select};
    use std::{format, string::String, vec::Vec};
    use winnow::Parser;

    /// What the reading that records nothing and the diagnosing reading each make of `text`.
    fn both_readings(text: &str) -> (Option<Layout>, Option<Layout>) {
        let quick = language_tag::<()>.parse_next(&mut Input::new(text)).ok();
        let diagnosing = language_tag::<Failure>.parse_next(&mut Input::new(text)).ok();
        (quick, diagnosing)
    }

    /// `de` and `count` variants of four digits, the one at `repeat` a copy of the first, then `tail`.
    fn variant_run(count: usize, repeat: Option<usize>, tail: &str) -> String {
        let variants: Vec<String> = (0..count)
            .map(|index| format!("-{:04}", if repeat == Some(index) { 0 } else { index }))
            .collect();
        format!("de{}{tail}", variants.concat())
    }

    #[test]
    fn both_readings_agree_on_runs_of_variants_past_the_pairwise_check() {
        for count in [8, 9, 63, 64, 65, 129, 1000] {
            for repeat in [None, Some(1), Some(count / 2), Some(count - 1)] {
                for tail in ["", "-x-a", "-_"] {
                    let text = variant_run(count, repeat, tail);
                    let (quick, diagnosing) = both_readings(&text);
                    assert_eq!(quick, diagnosing, "{count} variants, repeat {repeat:?}, tail {tail:?}");
                    let expected = (tail != "-_").then_some(if repeat.is_some() {
                        SubtagUniqueness::Duplicated
                    } else {
                        SubtagUniqueness::Unique
                    });
                    assert_eq!(
                        quick.map(|layout| layout.uniqueness()),
                        expected,
                        "{count} variants, repeat {repeat:?}, tail {tail:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn both_readings_agree_on_a_tag_of_the_longest_length() {
        let text = format!("en-a{}-bb", "-abcdefg".repeat(8191));
        assert_eq!(text.len(), MAX_LENGTH);
        let (quick, diagnosing) = both_readings(&text);
        assert!(quick.is_some());
        assert_eq!(quick, diagnosing);
    }

    /// Subtags of every shape the grammar tells apart, the pieces of the grandfathered tags, and text no subtag holds.
    const SUBTAGS: [&str; 44] = [
        "",
        "a",
        "B",
        "i",
        "I",
        "u",
        "t",
        "x",
        "X",
        "1",
        "en",
        "zh",
        "ZH",
        "abc",
        "min",
        "nan",
        "Latn",
        "abcde",
        "DE",
        "419",
        "41",
        "1996",
        "1ab",
        "rozaj",
        "abcdefgh",
        "abcdefghi",
        "12345678",
        "ca",
        "gregory",
        "art",
        "lojban",
        "cel",
        "gaulish",
        "no",
        "bok",
        "klingon",
        "GB",
        "oed",
        "sgn",
        "BE",
        "FR",
        "_",
        "\u{e9}",
        " ",
    ];

    /// Texts of 1 to 39 of [`SUBTAGS`] joined by `-`, among them well-formed, grandfathered and refused tags that fail at any subtag.
    fn near_tag() -> impl Strategy<Value = String> {
        vec(select(&SUBTAGS[..]), 1..40).prop_map(|subtags: Vec<&str>| subtags.join("-"))
    }

    proptest! {
        #[test]
        fn the_reading_that_records_nothing_accepts_what_the_diagnosing_reading_accepts_with_the_same_layout(text in near_tag()) {
            let (quick, diagnosing) = both_readings(&text);
            prop_assert_eq!(quick, diagnosing);
        }
    }
}
