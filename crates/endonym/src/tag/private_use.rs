//! The private use section of a tag.

use crate::subtag::{PrivateUseSubtag, Subtags};
use core::fmt;

/// The private use section of a tag (RFC 5646 section 2.2.7), made of `x` and the subtags after it, which either closes a normal tag or makes up a whole private use tag.
///
/// ```
/// use endonym::tag::LanguageTag;
///
/// let tag = LanguageTag::parse("az-Arab-x-AZE-derbend")?;
/// let private_use = tag
///     .private_use()
///     .ok_or_else(|| anyhow::anyhow!("{tag} has a private use section"))?;
/// assert_eq!(private_use.as_str(), "x-AZE-derbend");
/// assert!(private_use.subtags().eq(["aze", "derbend"]));
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Copy)]
pub struct PrivateUse<'a> {
    /// The section from its `x` through its last subtag, as written.
    text: &'a str,
    /// The subtags after the `x`, each led by `-`.
    subtags: &'a str,
}

// Shows the text, where a derive would show the parts it is read through.
impl fmt::Debug for PrivateUse<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "PrivateUse({:?})", self.as_str())
    }
}

impl fmt::Display for PrivateUse<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self.as_str(), formatter)
    }
}

impl<'a> PrivateUse<'a> {
    /// The private use section `text`, from its `x` through its last subtag, as the grammar has checked it; `None` only if `text` has no subtag after the `x`.
    pub(crate) fn new(text: &'a str) -> Option<PrivateUse<'a>> {
        let (_, subtags) = text.split_at_checked(text.find('-')?)?;
        Some(PrivateUse { text, subtags })
    }

    /// The subtags after the `x`, in written order; at least one.
    #[must_use]
    pub fn subtags(&self) -> Subtags<'a, PrivateUseSubtag> {
        Subtags::new(self.subtags, PrivateUseSubtag::from_checked)
    }

    /// The section from its `x` through its last subtag, as written.
    #[must_use]
    pub const fn as_str(&self) -> &'a str {
        self.text
    }
}

#[cfg(test)]
mod tests {
    use crate::tag::PrivateUse;
    use alloc::{format, string::ToString, vec::Vec};

    #[test]
    fn the_section_shows_its_text_as_written() {
        let shown = PrivateUse::new("X-AZE-derbend").map(|private_use| format!("{private_use} {private_use:?}"));
        assert_eq!(shown.as_deref(), Some("X-AZE-derbend PrivateUse(\"X-AZE-derbend\")"));
    }

    #[test]
    fn the_subtags_after_the_x_are_read_in_lowercase() {
        let private_use = PrivateUse::new("X-AZE-derbend");
        assert_eq!(private_use.map(|private_use| private_use.as_str()), Some("X-AZE-derbend"));
        assert_eq!(
            private_use.map(|private_use| private_use.subtags().map(|subtag| subtag.to_string()).collect::<Vec<_>>()),
            Some(["aze".to_string(), "derbend".to_string()].into())
        );
    }

    #[test]
    fn an_x_without_subtags_is_no_section() {
        assert!(PrivateUse::new("x").is_none());
    }
}
