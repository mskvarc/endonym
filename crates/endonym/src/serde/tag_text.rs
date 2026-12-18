//! The default storage serialises as its text and deserialises from any string.

use crate::tag::TagText;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use smol_str::SmolStr;

// The derives would need serde's derive macros, a dependency the feature does not take for one newtype.
impl Serialize for TagText {
    fn serialize<Z: Serializer>(&self, serializer: Z) -> Result<Z::Ok, Z::Error> {
        serializer.serialize_str(self.as_str())
    }
}

// The derives would need serde's derive macros, a dependency the feature does not take for one newtype.
impl<'de> Deserialize<'de> for TagText {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<TagText, D::Error> {
        SmolStr::deserialize(deserializer).map(TagText)
    }
}

#[cfg(test)]
mod tests {
    use crate::tag::TagText;

    #[test]
    fn the_text_round_trips_as_a_string() -> anyhow::Result<()> {
        let text = TagText::from("EN-gb");
        let json = serde_json::to_string(&text)?;
        assert_eq!(json, "\"EN-gb\"");
        assert_eq!(serde_json::from_str::<TagText>(&json)?, text);
        Ok(())
    }
}
