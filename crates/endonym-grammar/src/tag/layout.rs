//! The structure of a parsed tag, made of its kind, the byte offsets where its components end and its subtag uniqueness.

use crate::tag::{Grandfathered, SubtagUniqueness, TagKind};
use core::ops::Range;

/// The longest tag accepted, in bytes.
///
/// A longer text is refused with [`ParseErrorKind::TooLong`](crate::tag::ParseErrorKind::TooLong), and never truncated. RFC 5646 section 4.4.1 asks that a length limit be documented together with what happens to longer tags. The limit is far above the 35 characters that section asks every buffer to allow.
pub const MAX_LENGTH: usize = 65_535;

/// The structure of a well-formed tag, which records the alternative of `Language-Tag` the tag matches and where the components of `langtag` end (RFC 5646 section 2.1). [`parse_language_tag`](crate::tag::parse_language_tag) computes it once, and it is read without scanning the text again.
///
/// The components of a normal tag are the primary language, the extended language subtags, the script, the region, the variants and the extensions. Each is a range of byte offsets into the text it was parsed from. Every component after the primary language includes the `-` before each of its subtags, and an absent component is an empty range where it would have been. The private use section of a normal tag runs from the end of [`Layout::extensions`] to the end of the text. A private use or grandfathered tag has no components, so each range is `0..0`.
///
/// ```
/// use endonym_grammar::tag::{TagKind, parse_language_tag};
///
/// let text = "zh-cmn-Hans-CN-x-pinyin";
/// let layout = parse_language_tag(text)?;
/// assert_eq!(layout.kind(), TagKind::Normal);
/// assert_eq!(text.get(layout.language()), Some("zh"));
/// assert_eq!(text.get(layout.extlangs()), Some("-cmn"));
/// assert_eq!(text.get(layout.script()), Some("-Hans"));
/// assert_eq!(text.get(layout.region()), Some("-CN"));
/// assert_eq!(text.get(layout.extensions().end..), Some("-x-pinyin"));
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Layout {
    /// Which alternative of `Language-Tag` the tag matches.
    kind: TagKind,
    /// Where each component of a normal tag ends; zero for the other kinds.
    ends: ComponentEnds,
    /// Whether a variant or a singleton repeats.
    uniqueness: SubtagUniqueness,
}

/// The byte offsets where each component of a normal tag ends, in the order of the `langtag` production.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct ComponentEnds {
    /// End of the primary language subtag.
    pub(crate) language: u16,
    /// End of the extended language subtags.
    pub(crate) extlangs: u16,
    /// End of the script subtag.
    pub(crate) script: u16,
    /// End of the region subtag.
    pub(crate) region: u16,
    /// End of the variant subtags.
    pub(crate) variants: u16,
    /// End of the extensions; the private use section, if any, follows.
    pub(crate) extensions: u16,
}

impl ComponentEnds {
    /// The ends of a tag whose last component is its language, with every later component empty where the extended language subtags end.
    pub(crate) const fn of_language(language: u16, extlangs: u16) -> ComponentEnds {
        ComponentEnds {
            language,
            extlangs,
            script: extlangs,
            region: extlangs,
            variants: extlangs,
            extensions: extlangs,
        }
    }
}

impl Layout {
    /// The layout of a normal tag whose components end at `ends`, with `uniqueness` recording whether a variant or a singleton repeats.
    pub(crate) const fn normal(ends: ComponentEnds, uniqueness: SubtagUniqueness) -> Layout {
        Layout {
            kind: TagKind::Normal,
            ends,
            uniqueness,
        }
    }

    /// The layout of a private use tag, which has no components, every range `0..0` and nothing that can repeat.
    pub(crate) const fn private_use() -> Layout {
        Layout {
            kind: TagKind::PrivateUse,
            ends: ComponentEnds::of_language(0, 0),
            uniqueness: SubtagUniqueness::Unique,
        }
    }

    /// The layout of the grandfathered tag `tag`.
    pub(crate) const fn grandfathered(tag: Grandfathered) -> Layout {
        Layout {
            kind: TagKind::Grandfathered(tag),
            ends: ComponentEnds::of_language(0, 0),
            uniqueness: SubtagUniqueness::Unique,
        }
    }

    /// The layout made of the parts [`parse_language_tag`](crate::tag::parse_language_tag) computes, which are the kind, the byte offset where each component of a normal tag ends in the order of the component accessors, and the uniqueness.
    ///
    /// Not part of the API. Code generated from a parse calls it to build a tag in a `const` or `static` item. A layout no parse of its text produced gives that text wrong components but never causes a panic.
    #[doc(hidden)]
    #[must_use]
    pub const fn from_parts(kind: TagKind, ends: [u16; 6], uniqueness: SubtagUniqueness) -> Layout {
        let [language, extlangs, script, region, variants, extensions] = ends;
        Layout {
            kind,
            ends: ComponentEnds {
                language,
                extlangs,
                script,
                region,
                variants,
                extensions,
            },
            uniqueness,
        }
    }

    /// The byte offset where each component of a normal tag ends, in the order of the component accessors. These are the parts [`Layout::from_parts`] takes beside the kind and the uniqueness.
    ///
    /// Not part of the API. Code generators read it to write a tag's layout into a `const` or `static` item.
    #[doc(hidden)]
    #[must_use]
    pub const fn ends(&self) -> [u16; 6] {
        let ComponentEnds {
            language,
            extlangs,
            script,
            region,
            variants,
            extensions,
        } = self.ends;
        [language, extlangs, script, region, variants, extensions]
    }

    /// Which alternative of `Language-Tag` the tag matches.
    #[must_use]
    pub const fn kind(&self) -> TagKind {
        self.kind
    }

    /// Whether a variant or a singleton repeats; always [`SubtagUniqueness::Unique`] for private use and grandfathered tags.
    #[must_use]
    pub const fn uniqueness(&self) -> SubtagUniqueness {
        self.uniqueness
    }

    /// The primary language subtag of a normal tag, from byte 0 with no `-` before it; `0..0` for the other kinds.
    #[must_use]
    pub fn language(&self) -> Range<usize> {
        span(0, self.ends.language)
    }

    /// The extended language subtags, each led by `-`.
    #[must_use]
    pub fn extlangs(&self) -> Range<usize> {
        span(self.ends.language, self.ends.extlangs)
    }

    /// The script subtag, led by `-`.
    #[must_use]
    pub fn script(&self) -> Range<usize> {
        span(self.ends.extlangs, self.ends.script)
    }

    /// The region subtag, led by `-`.
    #[must_use]
    pub fn region(&self) -> Range<usize> {
        span(self.ends.script, self.ends.region)
    }

    /// The variant subtags, each led by `-`.
    #[must_use]
    pub fn variants(&self) -> Range<usize> {
        span(self.ends.region, self.ends.variants)
    }

    /// The extensions, each subtag led by `-`, in the order written.
    #[must_use]
    pub fn extensions(&self) -> Range<usize> {
        span(self.ends.variants, self.ends.extensions)
    }
}

/// The byte range from `start` to `end`.
fn span(start: u16, end: u16) -> Range<usize> {
    usize::from(start)..usize::from(end)
}

#[cfg(test)]
mod tests {
    use crate::tag::{Grandfathered, Layout, ParseError, SubtagUniqueness, TagKind, parse_language_tag};

    #[test]
    fn a_layout_built_from_the_parts_of_a_parse_equals_the_parse() -> Result<(), ParseError> {
        assert_eq!(
            Layout::from_parts(TagKind::Normal, [2, 6, 11, 14, 19, 25], SubtagUniqueness::Unique),
            parse_language_tag("zh-cmn-Hans-CN-1996-a-bbb-x-pinyin")?
        );
        assert_eq!(
            Layout::from_parts(TagKind::Grandfathered(Grandfathered::IKlingon), [0; 6], SubtagUniqueness::Unique),
            parse_language_tag("i-klingon")?
        );
        assert_eq!(
            Layout::from_parts(TagKind::Normal, [2, 2, 2, 2, 12, 12], SubtagUniqueness::Duplicated),
            parse_language_tag("de-1996-1996")?
        );
        assert_eq!(parse_language_tag("zh-cmn-Hans-CN-1996-a-bbb-x-pinyin")?.ends(), [2, 6, 11, 14, 19, 25]);
        Ok(())
    }
}
