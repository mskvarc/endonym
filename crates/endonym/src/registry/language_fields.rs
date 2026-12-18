//! The fields only language and extended language records have.

#[cfg(feature = "bundled-registry")]
use crate::registry::table_row::row_value;
use crate::{
    registry::{FieldName, LoadError, Scope, record_reader::RecordReader},
    subtag::{Language, Script},
};

/// The fields `Suppress-Script`, `Macrolanguage` and `Scope`, which RFC 5646 section 3.1.2 allows only in language and extended language records.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct LanguageFields {
    /// The script from the `Suppress-Script` field (RFC 5646 section 3.1.9), such as `Latn` for `en`; `None` when the record has no such field.
    suppress_script: Option<Script>,
    /// The encompassing language from the `Macrolanguage` field (RFC 5646 section 3.1.10), such as `no` for `nb`; `None` when the record has no such field.
    macrolanguage: Option<Language>,
    /// `Scope`, or the individual language its absence means.
    scope: Scope,
}

/// The `Suppress-Script`, `Macrolanguage` and `Scope` fields of a table row.
#[cfg(feature = "bundled-registry")]
pub(crate) type LanguageFieldsRow = (Option<&'static str>, Option<&'static str>, Scope);

impl LanguageFields {
    /// The fields a table row spells.
    #[cfg(feature = "bundled-registry")]
    pub(crate) const fn from_row(row: LanguageFieldsRow) -> LanguageFields {
        let (suppress_script, macrolanguage, scope) = row;
        LanguageFields {
            suppress_script: row_value!(Script, optional suppress_script),
            macrolanguage: row_value!(Language, optional macrolanguage),
            scope,
        }
    }

    /// The fields of the record `reader` reads.
    ///
    /// # Errors
    ///
    /// A [`LoadError`] for a value that is not a subtag of its field's type, or a `Scope` RFC 5646 section 3.1.11 does not permit.
    pub(crate) fn read(reader: &RecordReader<'_>) -> Result<LanguageFields, LoadError> {
        Ok(LanguageFields {
            suppress_script: reader.value(FieldName::SuppressScript)?,
            macrolanguage: reader.value(FieldName::Macrolanguage)?,
            scope: reader.scope()?,
        })
    }

    /// The script the `Suppress-Script` field names; `None` when the record has no such field.
    pub(crate) const fn suppress_script(&self) -> Option<Script> {
        self.suppress_script
    }

    /// The language the `Macrolanguage` field names; `None` when the record has no such field.
    pub(crate) const fn macrolanguage(&self) -> Option<Language> {
        self.macrolanguage
    }

    /// The kind of language the `Scope` field names, individual language when the record has no such field.
    pub(crate) const fn scope(&self) -> Scope {
        self.scope
    }
}

/// Implements, in an `impl` block of a record type whose `language_fields` field is a [`LanguageFields`], the accessors of the fields only language and extended language records have.
macro_rules! language_field_accessors {
    () => {
        /// The script the language is written in so commonly that a tag should leave it out (RFC 5646 sections 3.1.9 and 4.1), such as `Latn` for `en`; `None` when the record names none.
        #[must_use]
        pub const fn suppress_script(&self) -> Option<$crate::subtag::Script> {
            self.language_fields.suppress_script()
        }

        /// The macrolanguage of ISO 639-3 that encompasses the language (RFC 5646 section 3.1.10), such as `no` for `nb`; `None` when the record names none.
        #[must_use]
        pub const fn macrolanguage(&self) -> Option<$crate::subtag::Language> {
            self.language_fields.macrolanguage()
        }

        /// The kind of language code under ISO 639 (RFC 5646 section 3.1.11).
        #[must_use]
        pub const fn scope(&self) -> $crate::registry::Scope {
            self.language_fields.scope()
        }
    };
}

pub(crate) use language_field_accessors;
