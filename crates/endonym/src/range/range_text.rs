//! What a basic and an extended language range share, which is their text in a storage and the conversions from and to text and tags.

/// Implements, for the range type `$range` with one field `text` and the grammar's check `$check`, the accessors of its storage, the conversions between storages, `FromStr`, `TryFrom<&str>` (borrowing), `TryFrom<String>` (into the default storage), the conversion into `String`, and the conversion from a [`LanguageTag`](crate::tag::LanguageTag). `$what` names the range in the docs, such as "a basic language range".
macro_rules! range_text {
    ($range:ident, $check:path, $what:literal) => {
        impl<S> $range<S> {
            /// The range `text`, a range the grammar accepts.
            pub(crate) const fn from_checked(text: S) -> $range<S> {
                $range { text }
            }

            /// The storage holding the text, as written.
            #[must_use]
            pub fn into_inner(self) -> S {
                self.text
            }

            /// The range with its text converted into the storage `T`, without parsing it again.
            ///
            /// `T::from` must keep the text, as the conversions between the standard string types do. A range whose text it changed gives unspecified answers, though never a panic.
            ///
            /// A range in a [`Cow`](alloc::borrow::Cow) that may borrow becomes one that borrows nothing through `String`.
            ///
            /// ```
            #[doc = concat!("use endonym::range::", stringify!($range), ";")]
            /// use std::borrow::Cow;
            ///
            #[doc = concat!("fn into_owned(range: ", stringify!($range), "<Cow<'_, str>>) -> ", stringify!($range), "<Cow<'static, str>> {")]
            ///     range.into_storage::<String>().into_storage()
            /// }
            #[doc = concat!("let range = into_owned(", stringify!($range), "::parse(Cow::from(\"de-CH\"))?);")]
            /// assert_eq!(range, "de-CH");
            /// # Ok::<(), anyhow::Error>(())
            /// ```
            #[must_use]
            pub fn into_storage<T: From<S> + AsRef<str>>(self) -> $range<T> {
                $range { text: T::from(self.text) }
            }
        }

        impl<S: AsRef<str>> $range<S> {
            /// The range as written.
            #[must_use]
            pub fn as_str(&self) -> &str {
                self.text.as_ref()
            }

            /// The range borrowing this one's text.
            #[must_use]
            pub fn as_borrowed(&self) -> $range<&str> {
                $range { text: self.as_str() }
            }

            /// The range with its text copied into the default storage.
            #[must_use]
            pub fn to_owned_range(&self) -> $range {
                $range {
                    text: $crate::tag::TagText::from(self.as_str()),
                }
            }
        }

        // Parses through the grammar; a derived `FromStr` would only forward the text to the field.
        impl ::core::str::FromStr for $range {
            type Err = $crate::range::ParseError;

            #[doc = concat!("Parses `text` as ", $what, " and copies it into the default storage.")]
            ///
            /// # Errors
            ///
            #[doc = concat!("The [`ParseError`](crate::range::ParseError) naming the first defect of `text` when it is not ", $what, ".")]
            fn from_str(text: &str) -> Result<$range, $crate::range::ParseError> {
                $check(text).map(|()| $range {
                    text: $crate::tag::TagText::from(text),
                })
            }
        }

        impl<'a> TryFrom<&'a str> for $range<&'a str> {
            type Error = $crate::range::ParseError;

            #[doc = concat!("Parses `text` as ", $what, " that borrows it.")]
            ///
            /// # Errors
            ///
            #[doc = concat!("The [`ParseError`](crate::range::ParseError) naming the first defect of `text` when it is not ", $what, ".")]
            fn try_from(text: &'a str) -> Result<$range<&'a str>, $crate::range::ParseError> {
                $check(text).map(|()| $range { text })
            }
        }

        impl TryFrom<::alloc::string::String> for $range {
            type Error = $crate::tag::Rejected<::alloc::string::String, $crate::range::ParseError>;

            #[doc = concat!("Parses `text` as ", $what, " and moves it into the default storage.")]
            ///
            /// # Errors
            ///
            #[doc = concat!("A [`Rejected`](crate::tag::Rejected) that returns `text` with the [`ParseError`](crate::range::ParseError) naming its first defect when it is not ", $what, ".")]
            fn try_from(text: ::alloc::string::String) -> Result<$range, Self::Error> {
                match $check(&text) {
                    Ok(()) => Ok($range {
                        text: $crate::tag::TagText::from(text),
                    }),
                    Err(error) => Err($crate::tag::Rejected::new(text, error)),
                }
            }
        }

        // Gives the text of the storage; a derive converts only into the field's own type.
        impl<S: Into<::alloc::string::String>> From<$range<S>> for ::alloc::string::String {
            /// The text of the range, as written.
            fn from(range: $range<S>) -> ::alloc::string::String {
                range.text.into()
            }
        }

        // Converts a tag into the range spelled like it, which no derive does.
        impl<S> From<$crate::tag::LanguageTag<S>> for $range<S> {
            /// The range spelled as `tag`, keeping its storage. Every well-formed tag is a basic range, and every basic range is an extended one.
            fn from(tag: $crate::tag::LanguageTag<S>) -> $range<S> {
                $range { text: tag.into_inner() }
            }
        }
    };
}

pub(crate) use range_text;
