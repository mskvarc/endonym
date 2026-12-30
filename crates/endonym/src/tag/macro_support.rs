//! The constructor the expansion of `tag!` calls, which builds a tag in a `const` item from the parts of a parse made at compile time.

use crate::tag::{LanguageTag, SubtagUniqueness, TagKind};
use endonym_grammar::tag::Layout;

impl<'a> LanguageTag<&'a str> {
    /// The tag `text` with the layout made of `kind`, `ends` and `uniqueness`, the parts a parse of `text` computes, with the ends in the order of the component accessors.
    ///
    /// Not part of the API. The expansion of [`tag!`](crate::tag!) calls it with the parts of the parse the macro made at compile time, which is what lets a tag initialise a `const` item. Parts that no parse of `text` gives make a tag whose accessors answer wrongly, though never with a panic.
    #[doc(hidden)]
    #[must_use]
    pub const fn from_macro(text: &'a str, kind: TagKind, ends: [u16; 6], uniqueness: SubtagUniqueness) -> LanguageTag<&'a str> {
        LanguageTag::from_parts(text, Layout::from_parts(kind, ends, uniqueness))
    }
}

#[cfg(test)]
mod tests {
    use crate::tag::{Grandfathered, LanguageTag, ParseError, SubtagUniqueness, TagKind};
    use alloc::{format, string::String, vec::Vec};
    use endonym_grammar::tag::parse_language_tag;

    #[test]
    fn the_parts_of_a_parse_build_the_parsed_tag_and_its_layout() -> Result<(), ParseError> {
        for text in [
            "zh-cmn-Hans-CN-1996-a-bbb-x-pinyin",
            "de-1996-1996",
            "x-whatever",
            "I-KLINGON",
            "zh-min-nan",
            "en",
        ] {
            let layout = parse_language_tag(text)?;
            let built = LanguageTag::from_macro(text, layout.kind(), layout.ends(), layout.uniqueness());
            assert_eq!(built.as_str(), text);
            assert_eq!(built.layout(), layout, "{text}");
        }
        Ok(())
    }

    /// Every accessor of `tag` and of its normal view, written out.
    fn every_accessor(tag: &LanguageTag<&str>) -> String {
        let normal = tag.as_normal().map(|normal| {
            format!(
                "{:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?}",
                normal.language(),
                normal.extlangs().collect::<Vec<_>>(),
                normal.script(),
                normal.region(),
                normal.variants().rev().collect::<Vec<_>>(),
                normal
                    .extensions()
                    .map(|extension| (extension.singleton(), extension.subtags().len(), extension.as_str()))
                    .collect::<Vec<_>>(),
                normal.private_use().map(|private_use| private_use.subtags().collect::<Vec<_>>()),
                normal.unicode_extension().map(|unicode| unicode.map(|unicode| unicode.as_str())),
                normal
                    .transformed_extension()
                    .map(|transformed| transformed.map(|transformed| transformed.as_str())),
            )
        });
        format!(
            "{:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {} {:?} {normal:?}",
            tag.kind(),
            tag.layout().uniqueness(),
            tag.as_grandfathered(),
            tag.language(),
            tag.script(),
            tag.region(),
            tag.private_use().map(|private_use| private_use.as_str()),
            tag.check_structure(),
            tag.canonical_case(),
            tag.to_canonical_case(),
        )
    }

    #[test]
    fn a_forged_layout_gives_answers_without_a_panic() {
        let forged = [
            ("en", TagKind::Normal, [9, 9, 9, 9, 9, 9], SubtagUniqueness::Unique),
            ("en-US-1996", TagKind::Normal, [5, 2, 9, 1, 0, 10], SubtagUniqueness::Unique),
            ("d\u{e9}-CH", TagKind::Normal, [2, 2, 2, 6, 6, 6], SubtagUniqueness::Duplicated),
            ("en-a-bbb-x", TagKind::Normal, [2, 2, 2, 2, 2, 4], SubtagUniqueness::Duplicated),
            ("", TagKind::Normal, [0; 6], SubtagUniqueness::Unique),
            (
                "abcdefghijklmnop-qrstuvwxyz",
                TagKind::Normal,
                [16, 27, 27, 27, 27, 27],
                SubtagUniqueness::Duplicated,
            ),
            ("en-US", TagKind::PrivateUse, [2, 2, 2, 5, 5, 5], SubtagUniqueness::Unique),
            ("x", TagKind::PrivateUse, [0; 6], SubtagUniqueness::Unique),
            (
                "en-US",
                TagKind::Grandfathered(Grandfathered::IKlingon),
                [2, 2, 2, 5, 5, 5],
                SubtagUniqueness::Duplicated,
            ),
            ("--", TagKind::Normal, [1, 2, 2, 2, 2, 2], SubtagUniqueness::Unique),
        ];
        for (text, kind, ends, uniqueness) in forged {
            let tag = LanguageTag::from_macro(text, kind, ends, uniqueness);
            assert!(!every_accessor(&tag).is_empty(), "{text}");
        }
        assert!(
            LanguageTag::from_macro("en", TagKind::Normal, [9, 9, 9, 9, 9, 9], SubtagUniqueness::Unique)
                .as_normal()
                .is_none()
        );
    }
}
