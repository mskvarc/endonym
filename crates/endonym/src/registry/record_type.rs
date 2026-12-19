//! The types of registry record.

/// The value of a record's `Type` field (RFC 5646 section 3.1.3), which decides the record's fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

impl RecordType {
    /// The type a `Type` field spells exactly as `value`; `None` for any other text.
    pub(crate) fn spelled(value: &str) -> Option<RecordType> {
        match value {
            "language" => Some(RecordType::Language),
            "extlang" => Some(RecordType::Extlang),
            "script" => Some(RecordType::Script),
            "region" => Some(RecordType::Region),
            "variant" => Some(RecordType::Variant),
            "grandfathered" => Some(RecordType::Grandfathered),
            "redundant" => Some(RecordType::Redundant),
            _unknown => None,
        }
    }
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
            assert_eq!(RecordType::spelled(text), Some(record_type));
        }
        assert_eq!(RecordType::spelled("Language"), None);
        assert_eq!(RecordType::spelled("ext-lang"), None);
    }
}
