//! The types of registry record.

use strum::EnumString;

/// The value of a record's `Type` field (RFC 5646 section 3.1.3), which decides the record's fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumString)]
#[strum(serialize_all = "lowercase")]
pub(crate) enum RecordType {
    /// `language`, the record of a primary language subtag, or of a range of them such as `qaa..qtz`.
    Language,
    /// `extlang`, the record of an extended language subtag, which names exactly one `Prefix`.
    Extlang,
    /// `script`, the record of a script subtag, or of a range of them such as `Qaaa..Qabx`.
    Script,
    /// `region`, the record of a region subtag, or of a range of them such as `QM..QZ`.
    Region,
    /// `variant`, the record of a variant subtag, which may name `Prefix` tags.
    Variant,
    /// `grandfathered`, the record of one of the 26 grandfathered tags, registered whole.
    Grandfathered,
    /// `redundant`, the record of a whole normal tag registered under RFC 3066, such as `zh-Hant`.
    Redundant,
}

#[cfg(test)]
mod tests {
    use crate::registry::record_type::RecordType;

    #[test]
    fn each_type_reads_as_rfc_5646_section_3_1_3_spells_it() {
        for (text, record_type) in [
            ("language", RecordType::Language),
            ("extlang", RecordType::Extlang),
            ("script", RecordType::Script),
            ("region", RecordType::Region),
            ("variant", RecordType::Variant),
            ("grandfathered", RecordType::Grandfathered),
            ("redundant", RecordType::Redundant),
        ] {
            assert_eq!(text.parse(), Ok(record_type));
        }
        assert!("Language".parse::<RecordType>().is_err());
        assert!("ext-lang".parse::<RecordType>().is_err());
    }
}
