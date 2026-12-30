//! The canonical form of the `-u-` and `-t-` extensions, which RFC 5646 section 4.5 leaves to the documents that define them.

use crate::{
    extension::{Field, Keyword, TransformedExtension, UnicodeExtension},
    subtag::{ExtensionSubtag, Singleton},
    tag::{Extension, NormalTag},
};
use alloc::vec::Vec;
use core::iter;

/// The subtags of `extension`, an extension of `normal`, in the canonical form the document defining it gives.
///
/// A `-u-` extension has its attributes in ASCII order and its keywords in the ASCII order of their keys (RFC 6067 section 2.1.1); a `-t-` extension has its source language first and its fields in the order of their separators (RFC 6497 section 2.3). The subtags within a keyword or a field keep their order, which both documents make significant, and repeated attributes, keys and separators keep theirs. Neither document removes a subtag, so the type or value `true` stays. Any other extension, and a `-u-` or `-t-` extension that breaks its own grammar, keeps its subtags as written. Every subtag is lowercase already, as both documents make canonical.
pub(crate) fn canonical_subtags(normal: &NormalTag<'_>, extension: Extension<'_>) -> Vec<ExtensionSubtag> {
    let singleton = extension.singleton();
    if singleton == Singleton::UNICODE
        && let Ok(Some(unicode)) = normal.unicode_extension()
    {
        return unicode_subtags(&unicode);
    }
    if singleton == Singleton::TRANSFORMED
        && let Ok(Some(transformed)) = normal.transformed_extension()
    {
        return transformed_subtags(&transformed);
    }
    extension.subtags().collect()
}

/// The subtags of `unicode` in canonical order, with the attributes sorted and then each keyword, in the order of its key, as its key and its types.
fn unicode_subtags(unicode: &UnicodeExtension<'_>) -> Vec<ExtensionSubtag> {
    let mut attributes: Vec<ExtensionSubtag> = unicode.attributes().collect();
    attributes.sort_unstable();
    let mut keywords: Vec<Keyword<'_>> = unicode.keywords().collect();
    keywords.sort_by_key(Keyword::key);
    let keywords = keywords
        .into_iter()
        .flat_map(|keyword| iter::once(ExtensionSubtag::from_checked(keyword.key().as_str())).chain(keyword.types()));
    attributes.into_iter().chain(keywords).collect()
}

/// The subtags of `transformed` in canonical order, with the source language first and then each field, in the order of its separator, as its separator and its subtags.
fn transformed_subtags(transformed: &TransformedExtension<'_>) -> Vec<ExtensionSubtag> {
    let source = transformed.source().into_iter().flat_map(|source| {
        let components = [
            Some(ExtensionSubtag::from_checked(source.language().as_str())),
            source.script().map(|script| ExtensionSubtag::from_checked(script.as_str())),
            source.region().map(|region| ExtensionSubtag::from_checked(region.as_str())),
        ];
        components
            .into_iter()
            .flatten()
            .chain(source.variants().map(|variant| ExtensionSubtag::from_checked(variant.as_str())))
    });
    let mut fields: Vec<Field<'_>> = transformed.fields().collect();
    fields.sort_by_key(Field::separator);
    let fields = fields
        .into_iter()
        .flat_map(|field| iter::once(ExtensionSubtag::from_checked(field.separator().as_str())).chain(field.subtags()));
    source.chain(fields).collect()
}
