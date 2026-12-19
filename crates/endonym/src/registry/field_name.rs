//! The names of the fields RFC 5646 defines for the registry's records.

use core::fmt::{self, Display, Formatter};

/// A field of a registry record (RFC 5646 section 3.1.2), spelled as the registry spells it; [`LoadError`](crate::registry::LoadError) names the field a defect is in.
///
/// Not exhaustive, because RFC 5646 section 3.1.2 says a later version may add fields, which a registry reader ignores until it knows them.
///
/// ```
/// use endonym::registry::FieldName;
///
/// assert_eq!(FieldName::PreferredValue.to_string(), "Preferred-Value");
/// assert_eq!(FieldName::SuppressScript.as_str(), "Suppress-Script");
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FieldName {
    /// `File-Date`, the date of the registry and the one field of its first record.
    FileDate,
    /// `Type`, the type of a record's subtag or tag.
    Type,
    /// `Subtag`, the subtag or the range of subtags a record registers.
    Subtag,
    /// `Tag`, the whole tag a grandfathered or redundant record registers.
    Tag,
    /// `Description`, a description of the subtag or tag, which may repeat.
    Description,
    /// `Added`, the date the record was added.
    Added,
    /// `Deprecated`, the date the record was deprecated.
    Deprecated,
    /// `Preferred-Value`, which names what replaces the subtag or tag.
    PreferredValue,
    /// `Prefix`, a tag an extended language or variant subtag is used after, which may repeat in a variant record.
    Prefix,
    /// `Suppress-Script`, the script a language is written in so commonly that the tag leaves it out.
    SuppressScript,
    /// `Macrolanguage`, the macrolanguage that encompasses a language.
    Macrolanguage,
    /// `Scope`, the kind of language code under ISO 639.
    Scope,
    /// `Comments`, further information, which may repeat.
    Comments,
}

impl FieldName {
    /// Every field, in declaration order, which is the order of [`FieldName::index`].
    pub(crate) const ALL: [FieldName; 13] = [
        FieldName::FileDate,
        FieldName::Type,
        FieldName::Subtag,
        FieldName::Tag,
        FieldName::Description,
        FieldName::Added,
        FieldName::Deprecated,
        FieldName::PreferredValue,
        FieldName::Prefix,
        FieldName::SuppressScript,
        FieldName::Macrolanguage,
        FieldName::Scope,
        FieldName::Comments,
    ];

    /// The fields RFC 5646 section 3.1.2 keeps out of script and region records.
    pub(crate) const NOT_IN_SCRIPT_OR_REGION: [FieldName; 5] = [
        FieldName::Tag,
        FieldName::Prefix,
        FieldName::SuppressScript,
        FieldName::Macrolanguage,
        FieldName::Scope,
    ];

    /// How many fields there are.
    pub(crate) const COUNT: usize = FieldName::ALL.len();

    /// The field spelled exactly `name` in the registry; `None` for a field RFC 5646 section 3.1.2 does not define.
    pub(crate) fn named(name: &str) -> Option<FieldName> {
        FieldName::ALL.into_iter().find(|field| field.as_str() == name)
    }

    /// The field name as the registry spells it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            FieldName::FileDate => "File-Date",
            FieldName::Type => "Type",
            FieldName::Subtag => "Subtag",
            FieldName::Tag => "Tag",
            FieldName::Description => "Description",
            FieldName::Added => "Added",
            FieldName::Deprecated => "Deprecated",
            FieldName::PreferredValue => "Preferred-Value",
            FieldName::Prefix => "Prefix",
            FieldName::SuppressScript => "Suppress-Script",
            FieldName::Macrolanguage => "Macrolanguage",
            FieldName::Scope => "Scope",
            FieldName::Comments => "Comments",
        }
    }

    /// Whether a record may hold the field more than once (RFC 5646 section 3.1.2), as it may hold `Description`, `Comments` and `Prefix`.
    pub(crate) const fn repeats(self) -> bool {
        matches!(self, FieldName::Description | FieldName::Comments | FieldName::Prefix)
    }

    /// The field's place among the fields, in declaration order.
    pub(crate) const fn index(self) -> usize {
        self as usize
    }
}

impl Display for FieldName {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.pad(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use crate::registry::FieldName;
    use alloc::format;

    #[test]
    fn a_field_name_reads_only_as_the_registry_spells_it() {
        assert_eq!(FieldName::named("Suppress-Script"), Some(FieldName::SuppressScript));
        assert_eq!(FieldName::named("File-Date"), Some(FieldName::FileDate));
        assert_eq!(FieldName::named("suppress-script"), None);
        assert_eq!(FieldName::named("Suppress_Script"), None);
    }

    #[test]
    fn every_field_displays_as_its_spelling_and_reads_back() {
        for field in FieldName::ALL {
            assert_eq!(format!("{field}"), field.as_str());
            assert_eq!(FieldName::named(field.as_str()), Some(field));
        }
        assert_eq!(format!("{:<10}|", FieldName::Tag), "Tag       |");
    }

    #[test]
    fn every_field_is_listed_at_its_index() {
        assert!(FieldName::ALL.iter().enumerate().all(|(position, field)| field.index() == position));
        assert_eq!(FieldName::Comments.index(), FieldName::COUNT - 1);
    }

    #[test]
    fn only_description_comments_and_prefix_repeat() {
        let repeating = [FieldName::Description, FieldName::Comments, FieldName::Prefix];
        for name in [
            FieldName::FileDate,
            FieldName::Type,
            FieldName::Subtag,
            FieldName::Tag,
            FieldName::Added,
            FieldName::Deprecated,
            FieldName::PreferredValue,
            FieldName::SuppressScript,
            FieldName::Macrolanguage,
            FieldName::Scope,
        ] {
            assert!(!name.repeats(), "{name}");
        }
        assert!(repeating.iter().all(|name| name.repeats()));
    }
}
