//! The rows the generated tables write records in, and their decoding into records at compile time.
//!
//! A row holds a record's values as checked text and numbers, so a table of thousands of records stays short; each record type decodes its row in a `const fn`, so the bundled tables are `static` and nothing is decoded at runtime.

use crate::tag::{LanguageTag, SubtagUniqueness, TagKind, TagText};
use endonym_grammar::tag::Layout;
use jiff::civil::Date;

/// A date as its year, month and day.
pub(crate) type DateRow = (i16, i8, i8);

/// A tag as its text, its kind and the end offset of each of its components, as a parse computes them. Every tag of the registry is valid, so no variant or singleton of it repeats.
pub(crate) type TagRow = (&'static str, TagKind, [u16; 6]);

/// The subtags of a subtag record, which are the first and, when the record registers a range, the last.
pub(crate) type SubtagsRow = (&'static str, Option<&'static str>);

/// The fields every record has, which are `Added`, `Deprecated`, and the `Description` and `Comments` fields, each body followed by a line feed.
pub(crate) type RegistrationRow = (DateRow, Option<DateRow>, &'static str, &'static str);

/// The date `row`, which the generator read from the registry; a row that names no day of the calendar fails the build.
pub(crate) const fn date(row: DateRow) -> Date {
    Date::constant(row.0, row.1, row.2)
}

/// The date `row`, if there is one.
pub(crate) const fn optional_date(row: Option<DateRow>) -> Option<Date> {
    match row {
        Some(row) => Some(date(row)),
        None => None,
    }
}

/// The tag `row`, with the layout the generator parsed from its text.
pub(crate) const fn tag(row: TagRow) -> LanguageTag {
    LanguageTag::from_parts(TagText::from_static(row.0), Layout::from_parts(row.1, row.2, SubtagUniqueness::Unique))
}

/// The tag `row`, if there is one.
pub(crate) const fn optional_tag(row: Option<TagRow>) -> Option<LanguageTag> {
    match row {
        Some(row) => Some(tag(row)),
        None => None,
    }
}

/// The subtag value of type `$type` that the checked text `$text` of a row spells, or for `optional` the value of an optional text.
///
/// A macro, because a `const fn` cannot call the subtag constructor it would take as a function pointer.
macro_rules! row_value {
    ($type:ident, $text:expr) => {
        $type::from_checked($text)
    };
    ($type:ident, optional $text:expr) => {
        match $text {
            Some(text) => Some($type::from_checked(text)),
            None => None,
        }
    };
}

/// The [`SubtagRange`](crate::registry::SubtagRange) of type `$type` that the [`SubtagsRow`] `$row` spells.
macro_rules! row_subtags {
    ($type:ident, $row:expr) => {{
        let (first, last) = $row;
        let first = $type::from_checked(first);
        $crate::registry::SubtagRange::new(
            first,
            match last {
                Some(last) => $type::from_checked(last),
                None => first,
            },
        )
    }};
}

pub(crate) use row_subtags;
pub(crate) use row_value;

#[cfg(test)]
mod tests {
    use crate::{
        registry::{
            SubtagRange,
            table_row::{date, optional_date, optional_tag, tag},
        },
        subtag::{Language, Region},
        tag::{Grandfathered, LanguageTag, TagKind},
    };
    use jiff::civil::Date;

    #[test]
    fn a_row_decodes_into_the_values_it_spells() -> anyhow::Result<()> {
        assert_eq!(date((2026, 11, 30)), Date::new(2026, 11, 30)?);
        assert_eq!(optional_date(None), None);
        let decoded = tag(("sl-rozaj-biske", TagKind::Normal, [2, 2, 2, 2, 14, 14]));
        assert_eq!(decoded, "sl-rozaj-biske".parse::<LanguageTag>()?);
        assert_eq!(decoded.as_normal().map(|tag| tag.variants().count()), Some(2));
        let klingon = optional_tag(Some(("i-klingon", TagKind::Grandfathered(Grandfathered::IKlingon), [0; 6])));
        assert_eq!(klingon.and_then(|tag| tag.as_grandfathered()), Some(Grandfathered::IKlingon));
        assert_eq!(row_value!(Language, optional Some("he")), Some("he".parse()?));
        assert_eq!(row_subtags!(Region, ("QM", Some("QZ"))), SubtagRange::new("QM".parse()?, "QZ".parse()?));
        assert_eq!(row_subtags!(Language, ("en", None)), SubtagRange::new("en".parse()?, "en".parse()?));
        Ok(())
    }
}
