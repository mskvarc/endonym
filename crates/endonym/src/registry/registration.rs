//! The fields every record of the registry has, whatever its type.

#[cfg(feature = "bundled-registry")]
use crate::registry::table_row::{RegistrationRow, date, optional_date};
use crate::registry::{FieldName, LoadError, record_reader::RecordReader, record_text::RecordText};
use jiff::civil::Date;

/// The fields every record has (RFC 5646 section 3.1.2), which say when it was added and deprecated and hold its descriptions and comments.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Registration {
    /// `Added`, the date the subtag or tag was registered.
    added: Date,
    /// `Deprecated`, the date it was deprecated; `None` while it is not.
    deprecated: Option<Date>,
    /// The `Description` and `Comments` fields, kept only with the `registry-descriptions` feature.
    text: RecordText,
}

impl Registration {
    /// The registration a table row spells.
    #[cfg(feature = "bundled-registry")]
    pub(crate) const fn from_row(row: RegistrationRow) -> Registration {
        let (added, deprecated, descriptions, comments) = row;
        Registration {
            added: date(added),
            deprecated: optional_date(deprecated),
            text: RecordText::from_row(descriptions, comments),
        }
    }

    /// The registration of the record `reader` reads.
    ///
    /// # Errors
    ///
    /// A [`LoadError`] when the record has no `Description` or `Added` field, or a date that is not one.
    pub(crate) fn read(reader: &RecordReader<'_>) -> Result<Registration, LoadError> {
        reader.at_least_one(FieldName::Description)?;
        Ok(Registration {
            added: reader.required_date(FieldName::Added)?,
            deprecated: reader.date(FieldName::Deprecated)?,
            text: RecordText::read(reader),
        })
    }

    /// The date of the `Added` field, when the subtag or tag was registered.
    pub(crate) const fn added(&self) -> Date {
        self.added
    }

    /// The date of the `Deprecated` field; `None` while the subtag or tag is not deprecated.
    pub(crate) const fn deprecated(&self) -> Option<Date> {
        self.deprecated
    }

    /// The unfolded `Description` and `Comments` bodies, which the `descriptions` and `comments` accessors of every record type read.
    #[cfg(feature = "registry-descriptions")]
    pub(crate) const fn text(&self) -> &RecordText {
        &self.text
    }
}

/// Implements, in an `impl` block of a record type whose `registration` field is a [`Registration`], the accessors of the fields every record has.
macro_rules! registration_accessors {
    () => {
        /// When the record was added to the registry (RFC 5646 section 3.1.2 `Added`). A grandfathered or redundant record carries the date its tag was registered under RFC 1766 or RFC 3066.
        #[must_use]
        pub const fn added(&self) -> ::jiff::civil::Date {
            self.registration.added()
        }

        /// When the subtag or tag was deprecated (RFC 5646 section 3.1.6); `None` while it is not.
        ///
        /// A deprecated subtag is still valid, but should not be used to form new tags; [`preferred_value`](Self::preferred_value), when there is one, replaces it. The date of a record deprecated before the registry existed can be earlier than [`added`](Self::added).
        #[must_use]
        pub const fn deprecated(&self) -> Option<::jiff::civil::Date> {
            self.registration.deprecated()
        }

        /// The descriptions (RFC 5646 section 3.1.5), each unfolded, in registry order; at least one is in the Latin script.
        #[cfg(feature = "registry-descriptions")]
        #[must_use]
        pub fn descriptions(&self) -> $crate::registry::TextFields<'_> {
            self.registration.text().descriptions()
        }

        /// The comments (RFC 5646 section 3.1.12), each unfolded, in registry order; often none.
        #[cfg(feature = "registry-descriptions")]
        #[must_use]
        pub fn comments(&self) -> $crate::registry::TextFields<'_> {
            self.registration.text().comments()
        }
    };
}

pub(crate) use registration_accessors;
