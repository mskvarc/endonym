//! A subtag value serialises as its text in the case RFC 5646 section 2.1.1 recommends and deserialises through its grammar.

use crate::{
    extension::{FieldSeparator, Key},
    subtag::{ExtensionSubtag, Extlang, Language, PrivateUseSubtag, Region, Script, Singleton, Variant},
};
use core::{
    fmt::{self, Display, Formatter},
    marker::PhantomData,
    str::FromStr,
};
use serde::{
    Deserialize,
    Deserializer,
    Serialize,
    Serializer,
    de::{Error, Visitor},
};

/// Reads a subtag value of type `T` from any string a deserializer holds, borrowed or not; `what` names the type in errors, such as "region subtag".
struct SubtagVisitor<T> {
    /// The kind of subtag, as errors name it.
    what: &'static str,
    /// The type read.
    value: PhantomData<T>,
}

impl<T> SubtagVisitor<T> {
    /// The visitor of values of type `T`, which errors name `what`.
    const fn new(what: &'static str) -> SubtagVisitor<T> {
        SubtagVisitor { what, value: PhantomData }
    }
}

impl<T: FromStr<Err: Display>> Visitor<'_> for SubtagVisitor<T> {
    type Value = T;

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "a {}", self.what)
    }

    fn visit_str<E: Error>(self, text: &str) -> Result<T, E> {
        text.parse()
            .map_err(|error| E::custom(format_args!("invalid {} \"{}\": {error}", self.what, text.escape_debug())))
    }
}

/// Implements `Serialize` and `Deserialize` for the subtag value `$type`, which errors name `$what`.
///
/// No derive fits, because the value serialises through `as_str` and deserialises through its grammar.
macro_rules! subtag_as_text {
    ($type:ident, $what:literal) => {
        impl Serialize for $type {
            fn serialize<Z: Serializer>(&self, serializer: Z) -> Result<Z::Ok, Z::Error> {
                serializer.serialize_str(self.as_str())
            }
        }

        impl<'de> Deserialize<'de> for $type {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<$type, D::Error> {
                deserializer.deserialize_str(SubtagVisitor::new($what))
            }
        }
    };
}

subtag_as_text!(Language, "language subtag");
subtag_as_text!(Extlang, "extended language subtag");
subtag_as_text!(Script, "script subtag");
subtag_as_text!(Region, "region subtag");
subtag_as_text!(Variant, "variant subtag");
subtag_as_text!(Singleton, "singleton");
subtag_as_text!(ExtensionSubtag, "extension subtag");
subtag_as_text!(PrivateUseSubtag, "private use subtag");
subtag_as_text!(Key, "key");
subtag_as_text!(FieldSeparator, "field separator");

#[cfg(test)]
mod tests {
    extern crate std;

    use crate::{
        extension::{FieldSeparator, Key},
        subtag::{Language, Region, Script},
    };
    use std::string::{String, ToString};

    #[test]
    fn a_subtag_serialises_in_its_recommended_case() -> anyhow::Result<()> {
        assert_eq!(serde_json::to_string(&"latn".parse::<Script>()?)?, "\"Latn\"");
        assert_eq!(serde_json::to_string(&"gb".parse::<Region>()?)?, "\"GB\"");
        assert_eq!(serde_json::to_string(&"CA".parse::<Key>()?)?, "\"ca\"");
        Ok(())
    }

    #[test]
    fn a_subtag_deserialises_from_any_string_in_any_case() -> anyhow::Result<()> {
        assert_eq!(serde_json::from_str::<Language>("\"DE\"")?, "de");
        assert_eq!(serde_json::from_str::<Region>(&String::from("\"\\u0047B\""))?, "GB");
        assert_eq!(serde_json::from_str::<FieldSeparator>("\"M0\"")?, "m0");
        Ok(())
    }

    #[test]
    fn text_that_is_no_subtag_of_the_type_fails_naming_it() {
        let error = serde_json::from_str::<Region>("\"DEU\"").map_err(|error| error.to_string());
        assert!(error.is_err_and(|message| message.starts_with("invalid region subtag \"DEU\": ")));
        let error = serde_json::from_str::<Script>("4").map_err(|error| error.to_string());
        assert!(error.is_err_and(|message| message.contains("expected a script subtag")));
    }
}
