//! Validity of a tag against the registry (RFC 5646 section 2.2.9).

use crate::{
    registry::{Subtag, SubtagRegistry},
    subtag::{Extlang, Variant, subtags::located},
    tag::{LanguageTag, StructureError},
};
use core::{error::Error, fmt};

/// Why a well-formed tag is not valid as of a registry's date (RFC 5646 section 2.2.9).
///
/// Not exhaustive, because a later release may report more defects.
///
/// ```
/// use endonym::{
///     registry::{BundledRegistry, Subtag, ValidityError, validate},
///     tag::LanguageTag,
/// };
///
/// let registry = BundledRegistry;
/// assert_eq!(
///     validate(&registry, &LanguageTag::parse("de-AB")?),
///     Err(ValidityError::Unregistered {
///         subtag: Subtag::Region("AB".parse()?),
///         offset: 3
///     })
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ValidityError {
    /// A language, script, region or variant subtag that the registry does not register in its position, alone or in a range, or an extended language subtag that is no extended language subtag there.
    Unregistered {
        /// The unregistered subtag, tagged with the position it holds in the tag, such as `Subtag::Region` for the `AB` of `de-AB`.
        subtag: Subtag,
        /// Byte offset of the subtag in the tag.
        offset: usize,
    },
    /// A defect the registry has no say in, which is a repeated variant or singleton or an extended language subtag in a reserved position.
    Structure(StructureError),
}

impl fmt::Display for ValidityError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValidityError::Unregistered { subtag, offset } => {
                write!(formatter, "{} subtag `{subtag}` at byte {offset} is not in the registry", subtag.type_name())
            }
            ValidityError::Structure(error) => fmt::Display::fmt(error, formatter),
        }
    }
}

// The wrapped error stands for the validity error, so its source is the validity error's source.
impl Error for ValidityError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ValidityError::Unregistered { .. } => None,
            ValidityError::Structure(error) => error.source(),
        }
    }
}

impl From<StructureError> for ValidityError {
    fn from(error: StructureError) -> ValidityError {
        ValidityError::Structure(error)
    }
}

/// Checks that `tag` is valid as of the date of `registry` (RFC 5646 section 2.2.9). A valid tag is grandfathered or private use, or has its primary language, extended language, script, region and variant subtags all in the registry and repeats no variant or singleton.
///
/// Subtags of extensions and of private use are not checked, since each extension defines their validity. A deprecated subtag is valid. Ranges of private use subtags, such as `qaa..qtz`, are in the registry, so `qaa` and `de-QM` are valid.
///
/// ```
/// use endonym::{
///     registry::{BundledRegistry, validate},
///     tag::LanguageTag,
/// };
///
/// let registry = BundledRegistry;
/// for valid in ["de-DE", "de-QM", "i-default", "zh-yue-HK", "x-whatever"] {
///     assert!(validate(&registry, &LanguageTag::parse(valid)?).is_ok());
/// }
/// assert!(validate(&registry, &LanguageTag::parse("xx")?).is_err());
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// # Errors
///
/// A [`ValidityError`] for the tag's first structural defect, or, in a tag without one, for its first subtag the registry does not register, in the order of the tag.
pub fn validate<S: AsRef<str>>(registry: &(impl SubtagRegistry + ?Sized), tag: &LanguageTag<S>) -> Result<(), ValidityError> {
    tag.check_structure()?;
    let Some(normal) = tag.as_normal() else {
        return Ok(());
    };
    let (text, layout) = (tag.as_str(), tag.layout());
    registered(registry.language(normal.language()), Subtag::Language(normal.language()), 0)?;
    for (offset, extlang) in located(text, layout.extlangs()) {
        let extlang = Extlang::from_checked(extlang);
        registered(registry.extlang(extlang), Subtag::Extlang(extlang), offset)?;
    }
    if let Some(script) = normal.script() {
        registered(registry.script(script), Subtag::Script(script), layout.script().start + 1)?;
    }
    if let Some(region) = normal.region() {
        registered(registry.region(region), Subtag::Region(region), layout.region().start + 1)?;
    }
    for (offset, variant) in located(text, layout.variants()) {
        let variant = Variant::from_checked(variant);
        registered(registry.variant(variant), Subtag::Variant(variant), offset)?;
    }
    Ok(())
}

/// Checks that `subtag`, at byte `offset` of its tag, has a `record`.
fn registered<R>(record: Option<R>, subtag: Subtag, offset: usize) -> Result<(), ValidityError> {
    record.map(|_| ()).ok_or(ValidityError::Unregistered { subtag, offset })
}

#[cfg(test)]
mod tests {
    use crate::registry::{Subtag, ValidityError};
    use alloc::string::ToString;

    #[test]
    fn a_message_names_the_type_of_the_unregistered_subtag() -> anyhow::Result<()> {
        assert_eq!(
            ValidityError::Unregistered {
                subtag: Subtag::Region("AB".parse()?),
                offset: 3
            }
            .to_string(),
            "region subtag `AB` at byte 3 is not in the registry"
        );
        assert_eq!(
            ValidityError::Unregistered {
                subtag: Subtag::Extlang("abc".parse()?),
                offset: 3
            }
            .to_string(),
            "extended language subtag `abc` at byte 3 is not in the registry"
        );
        Ok(())
    }
}
