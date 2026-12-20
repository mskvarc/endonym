//! The fields of one registry record, looked up by name and read into typed values.

use crate::{
    registry::{Date, FieldName, LoadError, Scope, SubtagRange, field_value::FieldValue, record_type::RecordType, subtag_value::SubtagValue},
    tag::{LanguageTag, ParseError},
};
use alloc::vec::Vec;
use endonym_grammar::record_jar::{FieldBody, FieldSpan, RecordSpan};

/// One record of a registry text, its fields found by name.
///
/// A field RFC 5646 section 3.1.2 does not define is ignored, as that section asks of a reader; a field it allows once is refused when it repeats. The record is read once, when the reader is made, and every lookup after that searches the fields kept then.
#[derive(Debug, Clone)]
pub(crate) struct RecordReader<'a> {
    /// Byte offset of the record in the registry.
    offset: usize,
    /// Each field that may occur once, at its [`FieldName::index`].
    single: [Option<FieldSpan<'a>>; FieldName::COUNT],
    /// Every field RFC 5646 section 3.1.2 defines, with its name, in registry order, which every field that may repeat is found in.
    defined: Vec<(FieldName, FieldSpan<'a>)>,
}

impl<'a> RecordReader<'a> {
    /// The fields of `record`, a record of a checked registry text.
    ///
    /// # Errors
    ///
    /// [`LoadError::RepeatedField`] at the second of two fields of a name that may occur once.
    pub(crate) fn new(record: RecordSpan<'a>) -> Result<RecordReader<'a>, LoadError> {
        let mut single = [None; FieldName::COUNT];
        let mut defined = Vec::new();
        for field in record.fields() {
            let Some(name) = FieldName::named(field.name()) else {
                continue;
            };
            defined.push((name, field));
            if !name.repeats()
                && let Some(slot) = single.get_mut(name.index())
                && slot.replace(field).is_some()
            {
                return Err(LoadError::RepeatedField {
                    field: name,
                    offset: field.offset(),
                });
            }
        }
        Ok(RecordReader {
            offset: record.offset(),
            single,
            defined,
        })
    }

    /// Byte offset of the record in the registry.
    pub(crate) const fn offset(&self) -> usize {
        self.offset
    }

    /// The field `name`, one that may occur once; `None` when the record has none.
    pub(crate) fn field(&self, name: FieldName) -> Option<FieldSpan<'a>> {
        self.single.get(name.index()).copied().flatten()
    }

    /// Every field `name`, in registry order.
    pub(crate) fn fields(&self, name: FieldName) -> impl Iterator<Item = FieldSpan<'a>> {
        self.defined.iter().filter(move |&&(defined, _)| defined == name).map(|&(_, field)| field)
    }

    /// The body of every field `name`, in registry order.
    pub(crate) fn bodies(&self, name: FieldName) -> impl Iterator<Item = FieldBody<'a>> {
        self.fields(name).map(|field| field.body())
    }

    /// The field `name`, one that may occur once and that the record's type requires.
    ///
    /// # Errors
    ///
    /// [`LoadError::MissingField`] at the record when it has none.
    pub(crate) fn required(&self, name: FieldName) -> Result<FieldSpan<'a>, LoadError> {
        self.field(name).ok_or(LoadError::MissingField {
            field: name,
            offset: self.offset(),
        })
    }

    /// Checks that the record has a field `name`, one that may repeat.
    ///
    /// # Errors
    ///
    /// [`LoadError::MissingField`] at the record when it has none.
    pub(crate) fn at_least_one(&self, name: FieldName) -> Result<(), LoadError> {
        self.fields(name).next().map(|_| ()).ok_or(LoadError::MissingField {
            field: name,
            offset: self.offset(),
        })
    }

    /// The one field `name`, one that may repeat but that the record's type requires exactly once.
    ///
    /// # Errors
    ///
    /// [`LoadError::MissingField`] at the record when it has none, [`LoadError::RepeatedField`] at the second when it has more.
    pub(crate) fn exactly_one(&self, name: FieldName) -> Result<FieldSpan<'a>, LoadError> {
        let mut fields = self.fields(name);
        let first = fields.next().ok_or(LoadError::MissingField {
            field: name,
            offset: self.offset(),
        })?;
        match fields.next() {
            Some(second) => Err(LoadError::RepeatedField {
                field: name,
                offset: second.offset(),
            }),
            None => Ok(first),
        }
    }

    /// The value of the one field `name`, one that may repeat but that the record's type requires exactly once.
    ///
    /// # Errors
    ///
    /// The errors of [`RecordReader::exactly_one`], and [`LoadError::InvalidValue`] or [`LoadError::InvalidTag`] when the value is not one of its type.
    pub(crate) fn exactly_one_value<T: FieldValue>(&self, name: FieldName) -> Result<T, LoadError> {
        parse(self.exactly_one(name)?.body(), name)
    }

    /// Checks that the record has none of the fields `names`, which RFC 5646 section 3.1.2 keeps out of records of its type.
    ///
    /// # Errors
    ///
    /// [`LoadError::MisplacedField`] at the first such field of the first name the record has.
    pub(crate) fn refuse(&self, names: &[FieldName]) -> Result<(), LoadError> {
        match names.iter().find_map(|&name| self.fields(name).next().map(|field| (name, field))) {
            Some((name, field)) => Err(LoadError::MisplacedField {
                field: name,
                offset: field.offset(),
            }),
            None => Ok(()),
        }
    }

    /// The value of the field `name`, a subtag or a tag; `None` when the record has none.
    ///
    /// # Errors
    ///
    /// [`LoadError::InvalidValue`] or [`LoadError::InvalidTag`] when the value is not one of its type.
    pub(crate) fn value<T: FieldValue>(&self, name: FieldName) -> Result<Option<T>, LoadError> {
        self.field(name).map(|field| parse(field.body(), name)).transpose()
    }

    /// The value of the field `name`, which the record's type requires.
    ///
    /// # Errors
    ///
    /// [`LoadError::MissingField`] when the record has none, [`LoadError::InvalidValue`] or [`LoadError::InvalidTag`] when the value is not one of its type.
    pub(crate) fn required_value<T: FieldValue>(&self, name: FieldName) -> Result<T, LoadError> {
        parse(self.required(name)?.body(), name)
    }

    /// The tags of every field `name`, in registry order.
    ///
    /// # Errors
    ///
    /// [`LoadError::InvalidValue`] at the first value that is not a well-formed tag, [`LoadError::InvalidTag`] at the first that fails its structure check.
    pub(crate) fn tags(&self, name: FieldName) -> Result<Vec<LanguageTag>, LoadError> {
        self.bodies(name).map(|body| parse(body, name)).collect()
    }

    /// The date of the field `name`; `None` when the record has none.
    ///
    /// # Errors
    ///
    /// [`LoadError::Syntax`] for a value that is not a `full-date`, [`LoadError::InvalidDate`] for one that names no day of the calendar.
    pub(crate) fn date(&self, name: FieldName) -> Result<Option<Date>, LoadError> {
        self.field(name).map(|field| date(field.body(), name)).transpose()
    }

    /// The date of the field `name`, which every record or the record's type requires.
    ///
    /// # Errors
    ///
    /// [`LoadError::MissingField`] when the record has none, and the errors of [`RecordReader::date`].
    pub(crate) fn required_date(&self, name: FieldName) -> Result<Date, LoadError> {
        date(self.required(name)?.body(), name)
    }

    /// The subtags of the `Subtag` field, which holds one subtag or a range `a..c` of subtags of one length in ascending order (RFC 5646 section 3.1.1).
    ///
    /// # Errors
    ///
    /// [`LoadError::MissingField`] without a `Subtag` field, [`LoadError::InvalidValue`] for an end that is not a subtag of type `T`, [`LoadError::InvalidRange`] for ends of different lengths or in descending order.
    pub(crate) fn subtags<T: SubtagValue>(&self) -> Result<SubtagRange<T>, LoadError> {
        let body = self.required(FieldName::Subtag)?.body();
        let Some((first, last)) = body.value_range() else {
            return parse(body, FieldName::Subtag).map(|subtag| SubtagRange::new(subtag, subtag));
        };
        let last_offset = body.offset().saturating_add(body.as_str().len().saturating_sub(last.len()));
        let first = parse_text::<T>(first, body.offset(), FieldName::Subtag)?;
        let last = parse_text::<T>(last, last_offset, FieldName::Subtag)?;
        if first.length() == last.length() && first <= last {
            Ok(SubtagRange::new(first, last))
        } else {
            Err(LoadError::InvalidRange { offset: body.offset() })
        }
    }

    /// The `Scope` field, or the individual language its absence means.
    ///
    /// # Errors
    ///
    /// [`LoadError::UnknownScope`] for a value other than the four RFC 5646 section 3.1.11 permits.
    pub(crate) fn scope(&self) -> Result<Scope, LoadError> {
        let Some(field) = self.field(FieldName::Scope) else {
            return Ok(Scope::Individual);
        };
        Scope::spelled(field.body().as_str()).ok_or(LoadError::UnknownScope { offset: field.body().offset() })
    }

    /// The type of the record, from its `Type` field.
    ///
    /// # Errors
    ///
    /// [`LoadError::MissingField`] without a `Type` field, [`LoadError::UnknownType`] for a value other than the seven RFC 5646 section 3.1.3 names.
    pub(crate) fn record_type(&self) -> Result<RecordType, LoadError> {
        let body = self.required(FieldName::Type)?.body();
        RecordType::spelled(body.as_str()).ok_or(LoadError::UnknownType { offset: body.offset() })
    }
}

/// The value of `body`, a body of the field `name` that holds one subtag or tag.
fn parse<T: FieldValue>(body: FieldBody<'_>, name: FieldName) -> Result<T, LoadError> {
    parse_text(body.as_str(), body.offset(), name)
}

/// The value `text`, which starts at byte `offset` of the registry, of the field `name`.
fn parse_text<T: FieldValue>(text: &str, offset: usize, name: FieldName) -> Result<T, LoadError> {
    let value: T = text.parse().map_err(|source: ParseError| LoadError::InvalidValue {
        field: name,
        offset: offset.saturating_add(source.offset()),
        source,
    })?;
    value.check().map_err(|source| LoadError::InvalidTag {
        field: name,
        offset: offset.saturating_add(source.offset()),
        source,
    })?;
    Ok(value)
}

/// The date `body` of the field `name` writes.
fn date(body: FieldBody<'_>, name: FieldName) -> Result<Date, LoadError> {
    Date::from_full_date(body.full_date()?).ok_or(LoadError::InvalidDate {
        field: name,
        offset: body.offset(),
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use crate::{
        registry::{FieldName, LoadError, Scope, SubtagRange, record_reader::RecordReader, record_type::RecordType},
        subtag::{Language, Region, Script},
    };
    use alloc::string::ToString;
    use anyhow::Error;
    use endonym_grammar::record_jar::parse_record_jar;

    /// The reader of the one record of `text`.
    pub(crate) fn reader(text: &str) -> anyhow::Result<RecordReader<'_>> {
        let record = parse_record_jar(text)?.next().ok_or_else(|| anyhow::anyhow!("no record"))?;
        Ok(RecordReader::new(record)?)
    }

    #[test]
    fn a_field_is_found_by_name_and_an_unknown_one_ignored() -> anyhow::Result<()> {
        let reader = reader("Type: region\nSubtag: BU\nX-Note: ignored\nPreferred-Value: MM\n")?;
        assert_eq!(reader.record_type()?, RecordType::Region);
        assert_eq!(reader.value::<Region>(FieldName::PreferredValue)?, Some("MM".parse()?));
        assert_eq!(reader.value::<Script>(FieldName::SuppressScript)?, None);
        Ok(())
    }

    #[test]
    fn a_field_allowed_once_is_refused_at_its_repeat() {
        let refused = reader("Type: region\nSubtag: BU\nSubtag: MM\n");
        assert!(matches!(
            refused.map_err(Error::downcast::<LoadError>),
            Err(Ok(LoadError::RepeatedField {
                field: FieldName::Subtag,
                offset: 24
            }))
        ));
    }

    #[test]
    fn a_range_is_two_subtags_of_one_length_in_ascending_order() -> anyhow::Result<()> {
        assert_eq!(
            reader("Subtag: qaa..qtz\n")?.subtags::<Language>()?,
            SubtagRange::new("qaa".parse()?, "qtz".parse()?)
        );
        assert_eq!(reader("Subtag: de\n")?.subtags::<Language>()?, SubtagRange::new("de".parse()?, "de".parse()?));
        assert!(matches!(
            reader("Subtag: qtz..qaa\n")?.subtags::<Language>(),
            Err(LoadError::InvalidRange { offset: 8 })
        ));
        assert!(matches!(
            reader("Subtag: qa..qtz\n")?.subtags::<Language>(),
            Err(LoadError::InvalidRange { offset: 8 })
        ));
        assert!(matches!(
            reader("Subtag: qaa..q_z\n")?.subtags::<Language>(),
            Err(LoadError::InvalidValue {
                field: FieldName::Subtag,
                offset: 14,
                ..
            })
        ));
        Ok(())
    }

    #[test]
    fn dates_are_full_dates_of_days_of_the_calendar() -> anyhow::Result<()> {
        assert_eq!(reader("Added: 2005-10-16\n")?.required_date(FieldName::Added)?.to_string(), "2005-10-16");
        assert!(matches!(
            reader("Added: 2005-02-30\n")?.required_date(FieldName::Added),
            Err(LoadError::InvalidDate {
                field: FieldName::Added,
                offset: 7,
            })
        ));
        assert!(matches!(
            reader("Added: 2005-2-3\n")?.required_date(FieldName::Added),
            Err(LoadError::Syntax(_))
        ));
        assert!(matches!(
            reader("Type: region\n")?.required_date(FieldName::Added),
            Err(LoadError::MissingField {
                field: FieldName::Added,
                offset: 0
            })
        ));
        Ok(())
    }

    #[test]
    fn a_scope_is_one_of_the_four_values_rfc_5646_permits() -> anyhow::Result<()> {
        assert_eq!(reader("Type: language\n")?.scope()?, Scope::Individual);
        assert_eq!(reader("Scope: collection\n")?.scope()?, Scope::Collection);
        assert!(matches!(reader("Scope: individual\n")?.scope(), Err(LoadError::UnknownScope { offset: 7 })));
        assert!(matches!(reader("Scope: dialect\n")?.scope(), Err(LoadError::UnknownScope { offset: 7 })));
        Ok(())
    }

    #[test]
    fn a_field_kept_out_of_a_type_is_refused_at_the_field() -> anyhow::Result<()> {
        let reader = reader("Type: language\nSubtag: de\nPrefix: x\n")?;
        assert!(matches!(
            reader.refuse(&[FieldName::Tag, FieldName::Prefix]),
            Err(LoadError::MisplacedField {
                field: FieldName::Prefix,
                offset: 26
            })
        ));
        assert!(matches!(reader.exactly_one(FieldName::Prefix).map(|field| field.body().as_str()), Ok("x")));
        Ok(())
    }

    #[test]
    fn a_field_required_once_is_refused_when_missing_or_repeated() -> anyhow::Result<()> {
        let repeated = reader("Prefix: zh\nPrefix: ar\n")?;
        assert!(matches!(
            repeated.exactly_one(FieldName::Prefix),
            Err(LoadError::RepeatedField {
                field: FieldName::Prefix,
                offset: 11
            })
        ));
        assert!(matches!(
            reader("Type: extlang\n")?.exactly_one(FieldName::Prefix),
            Err(LoadError::MissingField {
                field: FieldName::Prefix,
                offset: 0
            })
        ));
        assert!(matches!(
            reader("Type: extlang\n")?.at_least_one(FieldName::Description),
            Err(LoadError::MissingField {
                field: FieldName::Description,
                offset: 0
            })
        ));
        Ok(())
    }

    #[test]
    fn an_unknown_type_is_refused_at_its_value() -> anyhow::Result<()> {
        assert!(matches!(reader("Type: dialect\n")?.record_type(), Err(LoadError::UnknownType { offset: 6 })));
        Ok(())
    }
}
