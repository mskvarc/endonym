//! The record-jar format of the IANA Language Subtag Registry (RFC 5646 section 3.1.1), and the dates its fields hold. A registry is records of fields separated by `%%` lines, and a field body may be folded onto several lines.
//!
//! The format is checked once, for the whole text; the records and fields of a checked text are then read without failing.
//!
//! # Records and fields
//!
//! - [`parse_record_jar`]: checks a registry and returns its records, a [`RecordSplit`].
//! - [`RecordSpan`]: one record.
//! - [`FieldSplit`] and [`FieldSpan`]: the fields of a record, each a name and a [`FieldBody`].
//!
//! # Dates
//!
//! - [`FullDate`]: a date of the registry, the `full-date` of RFC 3339 that [`FieldBody::full_date`] reads.
//!
//! # Errors
//!
//! - [`ParseError`]: the first defect of a text and its byte offset, of a [`ParseErrorKind`].

mod field_body;
mod field_split;
mod full_date;
mod line_defect;
mod parse_error;
mod record_jar_rule;
mod record_split;

pub use field_body::FieldBody;
pub use field_split::{FieldSpan, FieldSplit};
pub use full_date::FullDate;
pub use parse_error::{ParseError, ParseErrorKind};
pub use record_jar_rule::parse_record_jar;
pub use record_split::{RecordSpan, RecordSplit};
