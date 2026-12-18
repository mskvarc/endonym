//! Parts generated from the ABNF of RFC 5646 section 2.1, built into a tag and read back. The tag is in canonical case, and its components are the parts it was built from, the extensions in the order of their singletons.

use crate::generator::{GeneratedParts, parts};
use endonym::{
    build::{ExtensionParts, TagParts},
    subtag::{ExtensionSubtag, Extlang, Language, PrivateUseSubtag, Region, Script, Singleton, Variant},
    tag::{LanguageTag, NormalTag},
};
use proptest::prelude::*;
use std::{fmt::Display, str::FromStr};

/// The parts of a tag as typed values.
#[derive(Debug, PartialEq)]
struct TypedParts {
    /// The primary language subtag, held in lowercase.
    language: Language,
    /// The extended language subtags, one at most.
    extlangs: Vec<Extlang>,
    /// The script subtag; `None` for parts without one.
    script: Option<Script>,
    /// The region subtag; `None` for parts without one.
    region: Option<Region>,
    /// The variant subtags, in order.
    variants: Vec<Variant>,
    /// The extensions, each its singleton and subtags.
    extensions: Vec<(Singleton, Vec<ExtensionSubtag>)>,
    /// The private use subtags after `x`; empty for parts without a private use section.
    private_use: Vec<PrivateUseSubtag>,
}

impl TypedParts {
    /// The parts `generated` reads as.
    fn of_generated(generated: &GeneratedParts) -> Result<TypedParts, TestCaseError> {
        Ok(TypedParts {
            language: value(&generated.language)?,
            extlangs: values(generated.extlang.as_slice())?,
            script: generated.script.as_deref().map(value).transpose()?,
            region: generated.region.as_deref().map(value).transpose()?,
            variants: values(&generated.variants)?,
            extensions: generated
                .extensions
                .iter()
                .map(|(singleton, subtags)| Ok((value(singleton)?, values(subtags)?)))
                .collect::<Result<_, TestCaseError>>()?,
            private_use: values(&generated.private_use)?,
        })
    }

    /// The parts `normal` reads as.
    fn of_tag(normal: &NormalTag<'_>) -> TypedParts {
        TypedParts {
            language: normal.language(),
            extlangs: normal.extlangs().collect(),
            script: normal.script(),
            region: normal.region(),
            variants: normal.variants().collect(),
            extensions: normal
                .extensions()
                .map(|extension| (extension.singleton(), extension.subtags().collect()))
                .collect(),
            private_use: normal.private_use().into_iter().flat_map(|section| section.subtags()).collect(),
        }
    }

    /// The builder's parts holding these.
    fn tag_parts(&self) -> TagParts {
        TagParts::builder()
            .language(self.language)
            .maybe_extlang(self.extlangs.first().copied())
            .maybe_script(self.script)
            .maybe_region(self.region)
            .variants(self.variants.clone())
            .extensions(
                self.extensions
                    .iter()
                    .map(|(singleton, subtags)| ExtensionParts::new(*singleton, subtags.clone()))
                    .collect::<Vec<_>>(),
            )
            .private_use(self.private_use.clone())
            .build()
    }

    /// These parts with the extensions in the order of their singletons.
    fn in_extension_order(mut self) -> TypedParts {
        self.extensions.sort_by_key(|(singleton, _)| *singleton);
        self
    }
}

/// `text` read as a value of `T`, or a failed test case naming it.
fn value<T: FromStr<Err: Display>>(text: &str) -> Result<T, TestCaseError> {
    text.parse().map_err(|error| TestCaseError::fail(format!("{text}: {error}")))
}

/// `texts` read as values of `T`.
fn values<T: FromStr<Err: Display>>(texts: &[String]) -> Result<Vec<T>, TestCaseError> {
    texts.iter().map(|text| value(text)).collect()
}

proptest! {
    #[test]
    fn built_parts_read_back_from_the_tag_in_canonical_case(generated in parts()) {
        let typed = TypedParts::of_generated(&generated)?;
        let tag = typed.tag_parts().to_tag().map_err(|error| TestCaseError::fail(format!("{generated:?}: {error}")))?;
        prop_assert_eq!(tag.canonical_case().to_string(), tag.as_str());
        let reparsed: LanguageTag = tag.as_str().parse().map_err(|error| TestCaseError::fail(format!("{tag}: {error}")))?;
        match reparsed.as_normal() {
            Some(normal) => prop_assert_eq!(TypedParts::of_tag(&normal), typed.in_extension_order()),
            None => prop_assert!(reparsed.as_grandfathered().is_some(), "{}", tag),
        }
    }
}
