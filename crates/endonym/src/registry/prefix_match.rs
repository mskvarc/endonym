//! Whether an extended language or variant subtag of a tag follows a `Prefix` of its record (RFC 5646 section 3.1.8).

use crate::{range::ExtendedRange, subtag::subtags::located, tag::LanguageTag};
use core::ops::Range;

/// Whether some tag of `prefixes`, read as an extended range, matches `head` under extended filtering (RFC 4647 section 3.3.2); `head` is the text of a tag up to, without, the subtag `prefixes` are of.
///
/// RFC 5646 section 3.1.8 recommends that a tag with the subtag match one of its prefixes under extended filtering, and that each subtag of that prefix stand before the subtag. Matching the head checks both at once. Extended filtering finds the prefix's subtags in order, so a prefix matches the head exactly when it matches the tag with all of its subtags before the subtag.
pub(crate) fn follows_a_prefix(prefixes: &[LanguageTag], head: &str) -> bool {
    prefixes.iter().any(|prefix| ExtendedRange::from(prefix.as_borrowed()).matches_subtags(head))
}

/// Each subtag of the component of `text` at `span`, whose subtags are each led by `-`, with its head, which is the text before the `-` that leads it.
pub(crate) fn with_heads(text: &str, span: Range<usize>) -> impl Iterator<Item = (&str, &str)> {
    located(text, span).filter_map(|(offset, subtag)| Some((text.get(..offset.checked_sub(1)?)?, subtag)))
}

/// Byte offset of the subtag whose head is `head`, which starts after the `-` that ends the head.
pub(crate) const fn offset_after(head: &str) -> usize {
    head.len() + 1
}

#[cfg(test)]
mod tests {
    use crate::{
        registry::prefix_match::{follows_a_prefix, offset_after, with_heads},
        tag::LanguageTag,
    };
    use alloc::vec::Vec;

    /// Each of `texts` parsed as a tag, as the `Prefix` fields of a record hold them.
    fn prefixes(texts: &[&str]) -> anyhow::Result<Vec<LanguageTag>> {
        Ok(texts.iter().map(|text| text.parse()).collect::<Result<_, _>>()?)
    }

    #[test]
    fn each_subtag_of_a_component_comes_with_the_text_before_it() {
        assert_eq!(
            with_heads("sl-IT-rozaj-biske-1994", 5..22).collect::<Vec<_>>(),
            [("sl-IT", "rozaj"), ("sl-IT-rozaj", "biske"), ("sl-IT-rozaj-biske", "1994")]
        );
        assert_eq!(with_heads("de", 2..2).count(), 0);
        assert_eq!(with_heads("de", 3..5).count(), 0);
    }

    #[test]
    fn a_subtag_starts_right_after_its_head() {
        let text = "sl-IT-rozaj-biske-1994";
        let offsets: Vec<usize> = with_heads(text, 5..22).map(|(head, _)| offset_after(head)).collect();
        assert_eq!(offsets, [6, 12, 18]);
    }

    /// In RFC 5646 section 3.1.8, "sl-IT-rozaj" matches the Prefix "sl", and "sl-rozaj-biske-1994" rather than "sl-1994-rozaj-biske" is the form to use.
    #[test]
    fn a_prefix_must_match_the_tag_before_the_subtag() -> anyhow::Result<()> {
        let resian = prefixes(&["sl"])?;
        assert!(follows_a_prefix(&resian, "sl-IT"));
        let standardized = prefixes(&["sl-rozaj", "sl-rozaj-biske", "sl-rozaj-njiva", "sl-rozaj-osojs", "sl-rozaj-solba"])?;
        assert!(follows_a_prefix(&standardized, "sl-rozaj-biske"));
        assert!(!follows_a_prefix(&standardized, "sl"));
        assert!(!follows_a_prefix(&standardized, "is"));
        assert!(!follows_a_prefix(&prefixes(&["de"])?, "en"));
        Ok(())
    }
}
