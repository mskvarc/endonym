//! A language tag serialises as its text and deserialises through the parser.

use crate::tag::LanguageTag;

serialize_as_text!(LanguageTag, "language tag");

#[cfg(test)]
mod tests {
    extern crate std;

    use crate::tag::LanguageTag;
    use std::string::{String, ToString};

    #[test]
    fn a_tag_serialises_as_its_text_as_written() -> anyhow::Result<()> {
        let tag: LanguageTag = "EN-latn".parse()?;
        assert_eq!(serde_json::to_string(&tag)?, "\"EN-latn\"");
        Ok(())
    }

    #[test]
    fn a_borrowed_tag_points_into_the_input() -> anyhow::Result<()> {
        let input = String::from("\"fr-CH\"");
        let tag: LanguageTag<&str> = serde_json::from_str(&input)?;
        assert_eq!(tag.as_str(), "fr-CH");
        assert!(input.as_bytes().as_ptr_range().contains(&tag.as_str().as_ptr()));
        Ok(())
    }

    #[test]
    fn a_malformed_tag_fails_with_its_defect_and_offset() {
        let error = serde_json::from_str::<LanguageTag>("\"en_US\"").map_err(|error| error.to_string());
        assert!(error.is_err_and(|message| message.starts_with("invalid language tag \"en_US\": invalid character '_' at byte 2")));
    }

    #[test]
    fn a_tag_round_trips_in_each_storage() -> anyhow::Result<()> {
        let owned: LanguageTag = "sl-IT-nedis".parse()?;
        let text = serde_json::to_string(&owned)?;
        assert_eq!(serde_json::from_str::<LanguageTag>(&text)?.as_str(), "sl-IT-nedis");
        assert_eq!(serde_json::from_str::<LanguageTag<String>>(&text)?.as_str(), "sl-IT-nedis");
        assert_eq!(serde_json::from_str::<LanguageTag<&str>>(&text)?.region(), Some("IT".parse()?));
        Ok(())
    }
}
