//! The scope of a primary or extended language subtag.

use core::fmt::{self, Display, Formatter};

/// What kind of language code a primary or extended language subtag is under ISO 639 (RFC 5646 section 3.1.11), from its record's `Scope` field.
///
/// A record without a `Scope` field is of an individual language. `Display` gives the value as the registry spells it, and `individual` for an individual language, a value the registry never writes.
///
/// Exhaustive, because RFC 5646 section 3.1.11 permits these four values and the individual language their absence means.
///
/// ```
/// use endonym::registry::{BundledRegistry, Scope, SubtagRegistry};
///
/// let registry = BundledRegistry;
/// let zh = registry
///     .language("zh".parse()?)
///     .map(|record| record.scope());
/// assert_eq!(zh, Some(Scope::Macrolanguage));
/// assert_eq!(Scope::PrivateUse.to_string(), "private-use");
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Scope {
    /// An individual language, as most are; the record has no `Scope` field.
    #[default]
    Individual,
    /// A macrolanguage of ISO 639-3, a group of closely related languages sometimes taken as one.
    Macrolanguage,
    /// A collection of languages related historically, geographically or linguistically, such as ISO 639-5 groups.
    Collection,
    /// A special code, such as `und` (undetermined) or `zxx` (no linguistic content).
    Special,
    /// A code ISO 639 reserves for private use, such as the range `qaa..qtz`.
    PrivateUse,
}

impl Scope {
    /// The four values a `Scope` field holds.
    const WRITTEN: [Scope; 4] = [Scope::Macrolanguage, Scope::Collection, Scope::Special, Scope::PrivateUse];

    /// The value as the registry spells it; `individual` for an individual language.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Scope::Individual => "individual",
            Scope::Macrolanguage => "macrolanguage",
            Scope::Collection => "collection",
            Scope::Special => "special",
            Scope::PrivateUse => "private-use",
        }
    }

    /// The scope a `Scope` field spells exactly as `value`; `None` for any other text, `individual` included, which section 3.1.11 does not list.
    pub(crate) fn spelled(value: &str) -> Option<Scope> {
        Scope::WRITTEN.into_iter().find(|scope| scope.as_str() == value)
    }
}

impl Display for Scope {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.pad(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use crate::registry::Scope;
    use alloc::format;

    #[test]
    fn each_value_of_rfc_5646_section_3_1_11_is_read_as_the_registry_spells_it() {
        for (text, scope) in [
            ("macrolanguage", Scope::Macrolanguage),
            ("collection", Scope::Collection),
            ("special", Scope::Special),
            ("private-use", Scope::PrivateUse),
        ] {
            assert_eq!(Scope::spelled(text), Some(scope));
            assert_eq!(scope.as_str(), text);
        }
        assert_eq!(Scope::spelled("private_use"), None);
        assert_eq!(Scope::spelled("Collection"), None);
        assert_eq!(Scope::spelled("individual"), None);
    }

    #[test]
    fn a_scope_displays_as_its_spelling_and_takes_a_width() {
        assert_eq!(format!("{}", Scope::Individual), "individual");
        assert_eq!(format!("{:>12}|", Scope::PrivateUse), " private-use|");
    }

    #[test]
    fn a_record_without_a_scope_is_of_an_individual_language() {
        assert_eq!(Scope::default(), Scope::Individual);
    }
}
