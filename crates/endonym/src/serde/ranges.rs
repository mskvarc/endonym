//! A basic or extended range serialises as its text and deserialises through the parser.

use crate::range::{BasicRange, ExtendedRange};

serialize_as_text!(BasicRange, "basic language range");
serialize_as_text!(ExtendedRange, "extended language range");

#[cfg(test)]
mod tests {
    extern crate std;

    use crate::range::{BasicRange, ExtendedRange};
    use std::string::{String, ToString};

    #[test]
    fn a_range_serialises_as_its_text_as_written() -> anyhow::Result<()> {
        assert_eq!(serde_json::to_string(&"DE-ch".parse::<BasicRange>()?)?, "\"DE-ch\"");
        assert_eq!(serde_json::to_string(&"DE-*-ch".parse::<ExtendedRange>()?)?, "\"DE-*-ch\"");
        Ok(())
    }

    #[test]
    fn a_borrowed_range_points_into_the_input() -> anyhow::Result<()> {
        let input = String::from("\"*-CH\"");
        let range: ExtendedRange<&str> = serde_json::from_str(&input)?;
        assert_eq!(range.as_str(), "*-CH");
        assert!(input.as_bytes().as_ptr_range().contains(&range.as_str().as_ptr()));
        Ok(())
    }

    #[test]
    fn a_malformed_range_fails_with_its_defect_and_offset() {
        let basic = serde_json::from_str::<BasicRange>("\"de-*\"").map_err(|error| error.to_string());
        assert!(basic.is_err_and(|message| message.contains("wildcard in a basic range of more than one subtag at byte 3")));
        let extended = serde_json::from_str::<ExtendedRange>("\"de-*x\"").map_err(|error| error.to_string());
        assert!(extended.is_err_and(|message| message.contains("invalid character '*' at byte 3")));
    }

    #[test]
    fn a_range_round_trips_in_each_storage() -> anyhow::Result<()> {
        let basic: BasicRange = "zh-Hant-CN".parse()?;
        let text = serde_json::to_string(&basic)?;
        assert_eq!(serde_json::from_str::<BasicRange>(&text)?, basic);
        assert_eq!(serde_json::from_str::<BasicRange<String>>(&text)?.as_str(), "zh-Hant-CN");
        assert_eq!(serde_json::from_str::<BasicRange<&str>>(&text)?.as_str(), "zh-Hant-CN");
        let extended: ExtendedRange = "de-*-DE".parse()?;
        let text = serde_json::to_string(&extended)?;
        assert_eq!(serde_json::from_str::<ExtendedRange>(&text)?, extended);
        assert_eq!(serde_json::from_str::<ExtendedRange<String>>(&text)?.as_str(), "de-*-DE");
        assert_eq!(serde_json::from_str::<ExtendedRange<&str>>(&text)?.as_str(), "de-*-DE");
        Ok(())
    }
}
