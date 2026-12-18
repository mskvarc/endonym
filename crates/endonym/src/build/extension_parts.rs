//! One extension of a tag to build.

use crate::subtag::{ExtensionSubtag, Singleton};
use alloc::vec::Vec;

/// One extension of a tag to build (RFC 5646 section 2.2.6), made of its singleton and its subtags in the order to write them.
///
/// The subtags are checked when the tag is written, and [`TagParts::to_tag`](crate::build::TagParts::to_tag) refuses an extension without any.
///
/// ```
/// use endonym::build::{ExtensionParts, TagParts};
///
/// let calendar = ExtensionParts::new("u".parse()?, ["ca".parse()?, "buddhist".parse()?]);
/// let tag = TagParts::builder()
///     .language("th".parse()?)
///     .extensions([calendar])
///     .build()
///     .to_tag()?;
/// assert_eq!(tag.as_str(), "th-u-ca-buddhist");
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ExtensionParts {
    /// The singleton that starts the extension.
    singleton: Singleton,
    /// The subtags after the singleton, in the order to write them.
    subtags: Vec<ExtensionSubtag>,
}

impl ExtensionParts {
    /// The extension of `singleton` and `subtags`, such as an array or a `Vec` of them.
    #[must_use]
    pub fn new(singleton: Singleton, subtags: impl Into<Vec<ExtensionSubtag>>) -> ExtensionParts {
        ExtensionParts {
            singleton,
            subtags: subtags.into(),
        }
    }

    /// The singleton that starts the extension.
    pub(crate) const fn singleton(&self) -> Singleton {
        self.singleton
    }

    /// The subtags after the singleton.
    pub(crate) const fn subtags(&self) -> &[ExtensionSubtag] {
        self.subtags.as_slice()
    }
}

#[cfg(test)]
mod tests {
    use crate::{build::ExtensionParts, tag::ParseError};

    #[test]
    fn an_extension_keeps_its_singleton_and_its_subtags_in_order() -> Result<(), ParseError> {
        let extension = ExtensionParts::new("B".parse()?, ["ccc".parse()?, "BBB".parse()?]);
        assert_eq!(extension.singleton(), "b");
        assert_eq!(extension.subtags(), ["ccc", "bbb"]);
        Ok(())
    }
}
