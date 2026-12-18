//! What RFC 5646 section 3.1 makes of each field of a registry loaded from its text, and every defect refused where it is.

use endonym::{
    registry::{FieldName, LoadError, OwnedRegistry, ParseErrorKind, SubtagRegistry},
    tag::StructureError,
};

/// The `File-Date` record and the separator after it.
const FILE_DATE: &str = "File-Date: 2026-11-30\n%%\n";

/// Byte offset of the record after [`FILE_DATE`].
const FIRST_RECORD: usize = FILE_DATE.len();

/// The registry of the `File-Date` record and `records`.
fn load(records: &str) -> Result<OwnedRegistry, LoadError> {
    OwnedRegistry::from_text(&format!("{FILE_DATE}{records}"))
}

#[test]
fn a_registry_of_one_record_of_each_type_loads() -> anyhow::Result<()> {
    let registry = load(concat!(
        "Type: language\nSubtag: zh\nDescription: Chinese\nAdded: 2005-10-16\nScope: macrolanguage\n%%\n",
        "Type: extlang\nSubtag: yue\nDescription: Yue Chinese\nAdded: 2009-07-29\nPreferred-Value: yue\nPrefix: zh\nMacrolanguage: zh\n%%\n",
        "Type: script\nSubtag: Hant\nDescription: Han (Traditional variant)\nAdded: 2005-10-16\n%%\n",
        "Type: region\nSubtag: QM..QZ\nDescription: Private use\nAdded: 2005-10-16\n%%\n",
        "Type: variant\nSubtag: 1994\nDescription: Standardized Resian orthography\nAdded: 2007-07-28\nPrefix: sl-rozaj\nPrefix: sl-rozaj-biske\n%%\n",
        "Type: grandfathered\nTag: i-klingon\nDescription: Klingon\nAdded: 1999-05-26\nDeprecated: 2004-02-24\nPreferred-Value: tlh\n%%\n",
        "Type: redundant\nTag: zh-Hant\nDescription: Chinese (Traditional)\nAdded: 2003-05-30\n",
    ))?;
    assert!(registry.extlang("yue".parse()?).is_some_and(|record| record.prefix().as_str() == "zh"));
    assert!(registry.region("QS".parse()?).is_some());
    assert_eq!(registry.variant("1994".parse()?).map(|record| record.prefixes().len()), Some(2));
    assert_eq!(registry.whole_tags().len(), 2);
    Ok(())
}

/// Implementations should ignore fields the document does not define (RFC 5646 section 3.1.2).
#[test]
fn a_field_rfc_5646_does_not_define_is_ignored() -> anyhow::Result<()> {
    let registry = load("Type: language\nSubtag: de\nDescription: German\nAdded: 2005-10-16\nX-Review: pending\n")?;
    assert!(registry.language("de".parse()?).is_some());
    Ok(())
}

#[test]
fn a_text_that_breaks_the_record_jar_format_is_refused_where_it_breaks() {
    let error = OwnedRegistry::from_text("File-Date: 2026-11-30\n%%").err();
    assert!(
        matches!(error, Some(LoadError::Syntax(syntax)) if (syntax.offset(), syntax.kind()) == (24, ParseErrorKind::MissingLineEnd)),
        "{error:?}"
    );
    let error = load("Type: language\nSubtag: de\nDescription: German\nAdded: 2005-10-6\n").err();
    assert!(
        matches!(error, Some(LoadError::Syntax(syntax)) if (syntax.offset(), syntax.kind()) == (FIRST_RECORD + 61, ParseErrorKind::InvalidDate)),
        "{error:?}"
    );
}

#[test]
fn a_registry_without_a_file_date_record_is_refused() {
    let error = OwnedRegistry::from_text("Type: language\nSubtag: de\nDescription: German\nAdded: 2005-10-16\n").err();
    assert!(
        matches!(
            error,
            Some(LoadError::MissingField {
                field: FieldName::FileDate,
                offset: 0
            })
        ),
        "{error:?}"
    );
}

#[test]
fn a_record_without_a_field_its_type_requires_is_refused_at_the_record() {
    for (records, field) in [
        ("Subtag: de\nDescription: German\nAdded: 2005-10-16\n", FieldName::Type),
        ("Type: language\nDescription: German\nAdded: 2005-10-16\n", FieldName::Subtag),
        ("Type: language\nSubtag: de\nAdded: 2005-10-16\n", FieldName::Description),
        ("Type: language\nSubtag: de\nDescription: German\n", FieldName::Added),
        (
            "Type: extlang\nSubtag: yue\nDescription: Yue\nAdded: 2009-07-29\nPrefix: zh\n",
            FieldName::PreferredValue,
        ),
        (
            "Type: extlang\nSubtag: yue\nDescription: Yue\nAdded: 2009-07-29\nPreferred-Value: yue\n",
            FieldName::Prefix,
        ),
        ("Type: redundant\nDescription: Chinese\nAdded: 2003-05-30\n", FieldName::Tag),
    ] {
        let error = load(records).err();
        assert!(
            matches!(error, Some(LoadError::MissingField { field: missing, offset: FIRST_RECORD }) if missing == field),
            "{records}: {error:?}"
        );
    }
}

#[test]
fn a_field_a_record_may_hold_once_is_refused_at_its_repeat() {
    let error = load("Type: region\nSubtag: BU\nDescription: Burma\nAdded: 2005-10-16\nDeprecated: 1989-12-05\nDeprecated: 1989-12-05\n").err();
    assert!(
        matches!(error, Some(LoadError::RepeatedField { field: FieldName::Deprecated, offset }) if offset == FIRST_RECORD + 84),
        "{error:?}"
    );
    let error = load("Type: extlang\nSubtag: yue\nDescription: Yue\nAdded: 2009-07-29\nPreferred-Value: yue\nPrefix: zh\nPrefix: ar\n").err();
    assert!(
        matches!(error, Some(LoadError::RepeatedField { field: FieldName::Prefix, offset }) if offset == FIRST_RECORD + 93),
        "{error:?}"
    );
}

/// Prefix belongs to extlang and variant records only, and Suppress-Script, Macrolanguage and Scope to language and extlang records only (RFC 5646 section 3.1.2).
#[test]
fn a_field_a_type_does_not_take_is_refused_at_the_field() {
    for (records, field, offset) in [
        (
            "Type: language\nSubtag: de\nDescription: German\nAdded: 2005-10-16\nPrefix: en\n",
            FieldName::Prefix,
            64,
        ),
        (
            "Type: region\nSubtag: DE\nDescription: Germany\nAdded: 2005-10-16\nSuppress-Script: Latn\n",
            FieldName::SuppressScript,
            63,
        ),
        (
            "Type: variant\nSubtag: 1996\nDescription: German orthography of 1996\nAdded: 2005-10-16\nScope: special\n",
            FieldName::Scope,
            85,
        ),
        (
            "Type: redundant\nTag: zh-Hant\nSubtag: zh\nDescription: Chinese\nAdded: 2003-05-30\n",
            FieldName::Subtag,
            29,
        ),
        (
            "Type: language\nSubtag: de\nTag: de-DE\nDescription: German\nAdded: 2005-10-16\n",
            FieldName::Tag,
            26,
        ),
        (
            "Type: language\nSubtag: de\nDescription: German\nAdded: 2005-10-16\nFile-Date: 2026-11-30\n",
            FieldName::FileDate,
            64,
        ),
    ] {
        let error = load(records).err();
        assert!(
            matches!(error, Some(LoadError::MisplacedField { field: misplaced, offset: at }) if misplaced == field && at == FIRST_RECORD + offset),
            "{records}: {error:?}"
        );
    }
}

#[test]
fn a_value_of_the_wrong_kind_is_refused_at_its_defect() {
    let error = load("Type: language\nSubtag: d_e\nDescription: German\nAdded: 2005-10-16\n").err();
    assert!(
        matches!(error, Some(LoadError::InvalidValue { field: FieldName::Subtag, offset, .. }) if offset == FIRST_RECORD + 24),
        "{error:?}"
    );
    let error = load("Type: variant\nSubtag: 1996\nDescription: German\nAdded: 2005-10-16\nPrefix: de_DE\n").err();
    assert!(
        matches!(error, Some(LoadError::InvalidValue { field: FieldName::Prefix, offset, .. }) if offset == FIRST_RECORD + 75),
        "{error:?}"
    );
    let error = load("Type: language\nSubtag: de\nDescription: German\nAdded: 2005-10-16\nSuppress-Script: Lat\n").err();
    assert!(
        matches!(
            error,
            Some(LoadError::InvalidValue {
                field: FieldName::SuppressScript,
                ..
            })
        ),
        "{error:?}"
    );
}

/// A body folds where its value has spaces (RFC 5646 section 3.1.1). A subtag has none, so a folded subtag is no subtag.
#[test]
fn a_folded_subtag_is_refused() {
    let error = load("Type: language\nSubtag: d\n e\nDescription: German\nAdded: 2005-10-16\n").err();
    assert!(matches!(error, Some(LoadError::InvalidValue { field: FieldName::Subtag, .. })), "{error:?}");
}

#[test]
fn a_date_of_no_day_of_the_calendar_is_refused() {
    let error = load("Type: language\nSubtag: de\nDescription: German\nAdded: 2005-02-30\n").err();
    assert!(
        matches!(error, Some(LoadError::InvalidDate { field: FieldName::Added, offset, .. }) if offset == FIRST_RECORD + 53),
        "{error:?}"
    );
}

#[test]
fn an_unknown_type_or_scope_is_refused_at_its_value() {
    let error = load("Type: dialect\nSubtag: de\nDescription: German\nAdded: 2005-10-16\n").err();
    assert!(
        matches!(error, Some(LoadError::UnknownType { offset }) if offset == FIRST_RECORD + 6),
        "{error:?}"
    );
    let error = load("Type: language\nSubtag: de\nDescription: German\nAdded: 2005-10-16\nScope: dialect\n").err();
    assert!(
        matches!(error, Some(LoadError::UnknownScope { offset }) if offset == FIRST_RECORD + 71),
        "{error:?}"
    );
}

/// A range holds the subtags of the same length between its ends, in order (RFC 5646 section 3.1.1).
#[test]
fn a_range_of_ends_of_two_lengths_or_in_descending_order_is_refused() {
    for range in ["qtz..qaa", "qa..qtz"] {
        let error = load(&format!("Type: language\nSubtag: {range}\nDescription: Private use\nAdded: 2005-10-16\n")).err();
        assert!(
            matches!(error, Some(LoadError::InvalidRange { offset }) if offset == FIRST_RECORD + 23),
            "{range}: {error:?}"
        );
    }
}

#[test]
fn a_subtag_or_tag_registered_twice_is_refused_at_the_later_record() {
    let twice = concat!(
        "Type: language\nSubtag: qaa..qtz\nDescription: Private use\nAdded: 2005-10-16\n%%\n",
        "Type: language\nSubtag: qbc\nDescription: Private\nAdded: 2005-10-16\n",
    );
    let error = load(twice).err();
    assert!(
        matches!(error, Some(LoadError::RegisteredTwice { offset }) if offset == FIRST_RECORD + 101),
        "{error:?}"
    );
    let sorted_first_but_written_later = concat!(
        "Type: language\nSubtag: qbc\nDescription: Private\nAdded: 2005-10-16\n%%\n",
        "Type: language\nSubtag: qaa..qtz\nDescription: Private use\nAdded: 2005-10-16\n",
    );
    let error = load(sorted_first_but_written_later).err();
    assert!(
        matches!(error, Some(LoadError::RegisteredTwice { offset }) if offset == FIRST_RECORD + 92),
        "{error:?}"
    );
    let twice = concat!(
        "Type: redundant\nTag: zh-Hant\nDescription: Chinese\nAdded: 2003-05-30\n%%\n",
        "Type: redundant\nTag: ZH-hant\nDescription: Chinese\nAdded: 2003-05-30\n",
    );
    let error = load(twice).err();
    assert!(
        matches!(error, Some(LoadError::RegisteredTwice { offset }) if offset == FIRST_RECORD + 92),
        "{error:?}"
    );
}

/// The grandfathered tags are the 26 of the ABNF, and a redundant tag is any other (RFC 5646 section 2.2.8).
#[test]
fn a_tag_that_does_not_fit_its_record_type_is_refused() {
    for (record_type, tag) in [("grandfathered", "zh-Hant"), ("redundant", "i-klingon")] {
        let error = load(&format!("Type: {record_type}\nTag: {tag}\nDescription: A tag\nAdded: 2003-05-30\n")).err();
        let offset = FIRST_RECORD + "Type: \nTag: ".len() + record_type.len();
        assert!(
            matches!(error, Some(LoadError::MismatchedTagType { offset: at }) if at == offset),
            "{record_type}: {error:?}"
        );
    }
}

/// The first record holds the File-Date field alone (RFC 5646 section 3.1.2), so a field after it belongs to a record whose `%%` line is missing.
#[test]
fn a_file_date_record_holding_another_field_is_refused_at_that_field() {
    let error = OwnedRegistry::from_text("File-Date: 2026-11-30\nType: language\nSubtag: de\nDescription: German\nAdded: 2005-10-16\n").err();
    assert!(
        matches!(
            error,
            Some(LoadError::MisplacedField {
                field: FieldName::Type,
                offset: 22
            })
        ),
        "{error:?}"
    );
}

/// RFC 5646 section 3.1.1 gives the registry no byte order mark.
#[test]
fn a_registry_starting_with_a_byte_order_mark_is_refused_at_its_start() {
    let error = OwnedRegistry::from_text("\u{feff}File-Date: 2026-11-30\n").err();
    assert!(matches!(error, Some(LoadError::Syntax(syntax)) if syntax.offset() == 0), "{error:?}");
}

/// A redundant tag is formed from registered subtags (RFC 5646 section 3.4 item 17), so it is a normal tag.
#[test]
fn a_redundant_record_of_a_private_use_tag_is_refused() {
    let head = "Type: redundant\nTag: ";
    let error = load(&format!("{head}x-foo\nDescription: Foo\nAdded: 2005-10-16\nPreferred-Value: de\n")).err();
    assert_eq!(
        error,
        Some(LoadError::MismatchedTagType {
            offset: FIRST_RECORD + head.len()
        })
    );
}

/// A Prefix contains a valid tag (RFC 5646 section 3.1.8), and no valid tag repeats a variant.
#[test]
fn a_tag_value_that_fails_its_structure_check_is_refused_at_its_defect() -> anyhow::Result<()> {
    let head = "Type: variant\nSubtag: rozaj\nDescription: Resian\nAdded: 2005-10-16\nPrefix: ";
    let error = load(&format!("{head}sl-1996-1996\n")).err();
    assert_eq!(
        error,
        Some(LoadError::InvalidTag {
            field: FieldName::Prefix,
            offset: FIRST_RECORD + head.len() + "sl-1996-".len(),
            source: StructureError::DuplicateVariant {
                variant: "1996".parse()?,
                offset: 8
            }
        })
    );
    Ok(())
}

/// A Prefix of two or three letters is a primary language in whatever case it is written (RFC 5646 section 2.1.1).
#[test]
fn an_extended_language_prefix_of_two_or_three_letters_loads_in_any_case() -> anyhow::Result<()> {
    let head = "Type: extlang\nSubtag: hak\nDescription: Hakka Chinese\nAdded: 2009-07-29\nPreferred-Value: hak\nPrefix: ";
    for prefix in ["ZH", "Sgn"] {
        let registry = load(&format!("{head}{prefix}\n"))?;
        assert!(
            registry.extlang("hak".parse()?).is_some_and(|record| record.prefix().as_str() == prefix),
            "{prefix}"
        );
    }
    Ok(())
}

/// An extended language subtag follows a primary language of two or three letters and nothing else (RFC 5646 section 2.2.2 rule 4 and the ABNF of section 2.1), so its Prefix is that language alone.
#[test]
fn an_extended_language_prefix_no_extended_language_can_follow_is_refused() {
    let head = "Type: extlang\nSubtag: hak\nDescription: Hakka Chinese\nAdded: 2009-07-29\nPreferred-Value: hak\nPrefix: ";
    for prefix in [
        "zh-yue",
        "x-foo",
        "i-klingon",
        "zh-x-foo",
        "zh-a-bbb",
        "zh-Hant",
        "zh-TW",
        "zh-1994",
        "abcd",
        "abcde",
    ] {
        let error = load(&format!("{head}{prefix}\n")).err();
        assert_eq!(
            error,
            Some(LoadError::InvalidExtlangPrefix {
                offset: FIRST_RECORD + head.len()
            }),
            "{prefix}"
        );
    }
}
