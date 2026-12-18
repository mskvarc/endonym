//! Serde support. A tag or a range is its text as written, and a subtag value is its text in the case RFC 5646 section 2.1.1 recommends.

/// Implements `Serialize` and `Deserialize` for the text type `$type<S>`, which has `as_str` and a `parse` that returns a `Rejected`; `$what` names it in errors, such as "language tag".
///
/// A value serialises as its text as written; the derives would write the storage, and a tag's layout, as a struct. It deserialises its storage first, so `$type<&str>` borrows from the input, and then parses it; a refusal becomes the deserializer's error, naming the text as serde names an invalid value, then the defect and its byte offset.
macro_rules! serialize_as_text {
    ($type:ident, $what:literal) => {
        impl<S: AsRef<str>> ::serde::Serialize for $type<S> {
            fn serialize<Z: ::serde::Serializer>(&self, serializer: Z) -> Result<Z::Ok, Z::Error> {
                serializer.serialize_str(self.as_str())
            }
        }

        impl<'de, S> ::serde::Deserialize<'de> for $type<S>
        where
            S: ::serde::Deserialize<'de> + AsRef<str>,
        {
            fn deserialize<D: ::serde::Deserializer<'de>>(deserializer: D) -> Result<$type<S>, D::Error> {
                $type::parse(S::deserialize(deserializer)?).map_err(|rejected| {
                    <D::Error as ::serde::de::Error>::custom(format_args!(
                        "invalid {} \"{}\": {}",
                        $what,
                        rejected.input().as_ref().escape_debug(),
                        rejected.error()
                    ))
                })
            }
        }
    };
}

mod language_tag;
mod ranges;
mod subtag_values;
mod tag_text;
