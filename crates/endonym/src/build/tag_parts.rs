//! The parts of a normal tag, and the tag they write.

use crate::{
    build::{BuildError, ExtensionParts},
    subtag::{ExtensionSubtag, Extlang, Language, PrivateUseSubtag, Region, Script, Variant},
    tag::{LanguageTag, ParseError, TagText},
};
use alloc::vec::Vec;
use bon::Builder;
use endonym_grammar::subtag::PRIVATE_USE_SINGLETON;
use smol_str::SmolStrBuilder;

/// The parts of a normal language tag (RFC 5646 section 2.1 `langtag`), set through a builder that requires the primary language and takes each other part when it is given.
///
/// Parts that spell one of the nine regular grandfathered tags, such as `zh` with the variant `guoyu`, make that grandfathered tag (RFC 5646 section 2.2.8), whose [`language`](crate::tag::LanguageTag::language) is `None`.
///
/// [`TagParts::to_tag`] writes the parts as a tag in the case RFC 5646 section 2.1.1 recommends, with the extensions in the order of their singletons, as section 4.5 orders them, and the variants in the order given. One extended language subtag can be set, since section 2.2.2 rule 4 reserves the positions of a second and a third; a builder takes each part once, so a second does not compile.
///
/// ```
/// use endonym::build::{ExtensionParts, TagParts};
///
/// let tag = TagParts::builder()
///     .language("SL".parse()?)
///     .region("it".parse()?)
///     .variants(["nedis".parse()?])
///     .extensions([
///         ExtensionParts::new("u".parse()?, ["co".parse()?, "phonebk".parse()?]),
///         ExtensionParts::new("a".parse()?, ["bbb".parse()?]),
///     ])
///     .private_use(["Dialect".parse()?])
///     .build()
///     .to_tag()?;
/// assert_eq!(tag.as_str(), "sl-IT-nedis-a-bbb-u-co-phonebk-x-dialect");
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Builder)]
#[builder(start_fn(doc {
    /// A builder of the parts of a tag. `language` is required; `extlang`, `script` and `region` each take a value, or an `Option` through `maybe_extlang`, `maybe_script` and `maybe_region`; `variants`, `extensions` and `private_use` take an array or a `Vec`. Each part is set at most once. `build()` returns the parts, which [`TagParts::to_tag`] writes as a tag.
}))]
pub struct TagParts {
    /// The primary language subtag (RFC 5646 section 2.2.1).
    language: Language,
    /// The extended language subtag (RFC 5646 section 2.2.2); `None` for a tag without one.
    extlang: Option<Extlang>,
    /// The script subtag (RFC 5646 section 2.2.3); `None` for a tag without one.
    script: Option<Script>,
    /// The region subtag (RFC 5646 section 2.2.4); `None` for a tag without one.
    region: Option<Region>,
    /// The variant subtags (RFC 5646 section 2.2.5), in the order to write them; none by default.
    #[builder(default, into)]
    variants: Vec<Variant>,
    /// The extensions (RFC 5646 section 2.2.6), in any order; none by default.
    #[builder(default, into)]
    extensions: Vec<ExtensionParts>,
    /// The subtags of the private use section after its `x` (RFC 5646 section 2.2.7), in the order to write them; none, the default, for a tag without the section.
    #[builder(default, into)]
    private_use: Vec<PrivateUseSubtag>,
}

impl TagParts {
    /// The tag the parts make, written in the case RFC 5646 section 2.1.1 recommends, with the extensions in the order of their singletons (section 4.5 step 1).
    ///
    /// ```
    /// use endonym::build::{ExtensionParts, TagParts};
    ///
    /// let tag = TagParts::builder()
    ///     .language("en".parse()?)
    ///     .extensions([
    ///         ExtensionParts::new("b".parse()?, ["bbb".parse()?]),
    ///         ExtensionParts::new("a".parse()?, ["aaa".parse()?]),
    ///     ])
    ///     .build()
    ///     .to_tag()?;
    /// assert_eq!(tag.as_str(), "en-a-aaa-b-bbb");
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Fails with [`EmptyExtension`](BuildError::EmptyExtension) for the first extension without subtags, else with [`Malformed`](BuildError::Malformed) when the text written is no well-formed tag, else with [`Structure`](BuildError::Structure) for the first repeated variant and then the first repeated singleton in the order the tag writes them.
    pub fn to_tag(&self) -> Result<LanguageTag, BuildError> {
        if let Some(extension) = self.extensions.iter().find(|extension| extension.subtags().is_empty()) {
            return Err(BuildError::EmptyExtension(extension.singleton()));
        }
        let tag = self.write()?;
        tag.check_structure()?;
        Ok(tag)
    }

    /// The parts written as a tag in the case RFC 5646 section 2.1.1 recommends, the extensions in the order of their singletons, and parsed for the layout; nothing is checked but what the grammar checks.
    ///
    /// # Errors
    ///
    /// The [`ParseError`] of the text written when it is no well-formed tag.
    pub(crate) fn write(&self) -> Result<LanguageTag, ParseError> {
        let mut text = SmolStrBuilder::new();
        text.push_str(self.language.as_str());
        push_subtags(&mut text, self.extlang.iter().map(Extlang::as_str));
        push_subtags(&mut text, self.script.iter().map(Script::as_str));
        push_subtags(&mut text, self.region.iter().map(Region::as_str));
        push_subtags(&mut text, self.variants.iter().map(Variant::as_str));
        let mut extensions: Vec<&ExtensionParts> = self.extensions.iter().collect();
        extensions.sort_by_key(|extension| extension.singleton());
        for extension in extensions {
            text.push('-');
            text.push_str(extension.singleton().as_str());
            push_subtags(&mut text, extension.subtags().iter().map(ExtensionSubtag::as_str));
        }
        if !self.private_use.is_empty() {
            text.push('-');
            text.push(PRIVATE_USE_SINGLETON);
            push_subtags(&mut text, self.private_use.iter().map(PrivateUseSubtag::as_str));
        }
        LanguageTag::parse(TagText(text.finish())).map_err(|rejected| rejected.error())
    }
}

/// Writes each of `subtags` to `text`, led by `-`.
fn push_subtags<'a>(text: &mut SmolStrBuilder, subtags: impl IntoIterator<Item = &'a str>) {
    for subtag in subtags {
        text.push('-');
        text.push_str(subtag);
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        build::{BuildError, ExtensionParts, TagParts},
        tag::{MAX_LENGTH, ParseErrorKind, StructureError},
    };
    use alloc::{vec, vec::Vec};

    #[test]
    fn the_language_alone_makes_a_tag() -> anyhow::Result<()> {
        assert_eq!(TagParts::builder().language("EN".parse()?).build().to_tag()?.as_str(), "en");
        Ok(())
    }

    #[test]
    fn every_part_is_written_in_canonical_case_and_in_its_place() -> anyhow::Result<()> {
        let tag = TagParts::builder()
            .language("ZH".parse()?)
            .extlang("YUE".parse()?)
            .script("hant".parse()?)
            .region("hk".parse()?)
            .variants(["ABCDE".parse()?])
            .extensions([ExtensionParts::new("T".parse()?, ["ZH".parse()?])])
            .private_use(["A".parse()?, "BC".parse()?])
            .build()
            .to_tag()?;
        assert_eq!(tag.as_str(), "zh-yue-Hant-HK-abcde-t-zh-x-a-bc");
        assert_eq!(tag.region(), Some("HK".parse()?));
        Ok(())
    }

    #[test]
    fn an_optional_part_is_also_set_from_an_option() -> anyhow::Result<()> {
        let tag = TagParts::builder()
            .language("de".parse()?)
            .maybe_extlang(None)
            .maybe_script(None)
            .maybe_region(Some("ch".parse()?))
            .build()
            .to_tag()?;
        assert_eq!(tag.as_str(), "de-CH");
        Ok(())
    }

    /// RFC 5646 section 4.5 step 1 orders extensions by singleton in ASCII order, so digits come before letters.
    #[test]
    fn extensions_are_written_in_the_order_of_their_singletons_and_keep_their_subtags_in_order() -> anyhow::Result<()> {
        let tag = TagParts::builder()
            .language("en".parse()?)
            .extensions([
                ExtensionParts::new("b".parse()?, ["ccc".parse()?, "bbb".parse()?]),
                ExtensionParts::new("A".parse()?, ["aaa".parse()?]),
                ExtensionParts::new("1".parse()?, ["one".parse()?]),
            ])
            .build()
            .to_tag()?;
        assert_eq!(tag.as_str(), "en-1-one-a-aaa-b-ccc-bbb");
        Ok(())
    }

    #[test]
    fn variants_keep_the_order_given() -> anyhow::Result<()> {
        let tag = TagParts::builder()
            .language("sl".parse()?)
            .variants(["rozaj".parse()?, "biske".parse()?, "1994".parse()?])
            .build()
            .to_tag()?;
        assert_eq!(tag.as_str(), "sl-rozaj-biske-1994");
        Ok(())
    }

    #[test]
    fn an_extension_without_subtags_is_refused_before_anything_else() -> anyhow::Result<()> {
        let parts = TagParts::builder()
            .language("de".parse()?)
            .variants(["1996".parse()?, "1996".parse()?])
            .extensions([
                ExtensionParts::new("b".parse()?, ["bb".parse()?]),
                ExtensionParts::new("a".parse()?, Vec::new()),
            ])
            .build();
        assert_eq!(parts.to_tag(), Err(BuildError::EmptyExtension("a".parse()?)));
        Ok(())
    }

    #[test]
    fn a_repeated_singleton_is_refused_in_any_case() -> anyhow::Result<()> {
        let parts = TagParts::builder()
            .language("en".parse()?)
            .extensions([
                ExtensionParts::new("a".parse()?, ["aaa".parse()?]),
                ExtensionParts::new("A".parse()?, ["bbb".parse()?]),
            ])
            .build();
        assert_eq!(
            parts.to_tag(),
            Err(BuildError::Structure(StructureError::DuplicateSingleton {
                singleton: "a".parse()?,
                offset: 9
            }))
        );
        Ok(())
    }

    /// Under RFC 5646 section 2.1, `extlang` follows only a primary language of two or three letters.
    #[test]
    fn an_extended_language_after_a_long_primary_language_is_malformed() -> anyhow::Result<()> {
        let parts = TagParts::builder().language("abcde".parse()?).extlang("yue".parse()?).build();
        assert!(matches!(
            parts.to_tag(),
            Err(BuildError::Malformed(error)) if error.offset() == 6 && matches!(error.kind(), ParseErrorKind::Misplaced { .. })
        ));
        Ok(())
    }

    /// RFC 5646 section 4.4.1 asks that a length limit be documented; the grammar's is `MAX_LENGTH` bytes.
    #[test]
    fn a_tag_longer_than_the_limit_is_malformed() -> anyhow::Result<()> {
        let (language, subtag) = ("en".parse()?, "abcdefgh".parse()?);
        let fits = (MAX_LENGTH - "en-x".len()) / "-abcdefgh".len();
        let parts = |count: usize| TagParts::builder().language(language).private_use(vec![subtag; count]).build();
        assert!(parts(fits).to_tag().is_ok());
        assert!(matches!(
            parts(fits + 1).to_tag(),
            Err(BuildError::Malformed(error)) if error.kind() == ParseErrorKind::TooLong
        ));
        Ok(())
    }
}
