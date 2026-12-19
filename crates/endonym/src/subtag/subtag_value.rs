//! What every subtag value shares. A value is read from text through the grammar, and compares with text regardless of case, as RFC 5646 section 2.1.1 compares subtags.

/// Implements, for the subtag value `$type` with `from_checked` and `as_str`, `FromStr` through the grammar's validator `$check` with its error `$error`, `Display` showing the value as `as_str` gives it, `AsRef<str>`, and equality with `str` and `&str` in both directions, ignoring case.
///
/// `$what` names the subtag in the docs, such as "region subtag", and `$refused` says which texts are refused, such as "neither two letters nor three digits". The value holds its subtag in one case, and a text in any other case names the same subtag; no derive compares a value with a foreign type or reaches text through a method.
macro_rules! subtag_value {
    ($type:ident, $check:path, $error:ident, $what:literal, $refused:literal) => {
        // Checks the text against the subtag's grammar and stores it in its recommended case, which no derive does.
        impl ::core::str::FromStr for $type {
            type Err = $error;

            #[doc = concat!("Reads `text` as one ", $what, ", in any case.")]
            ///
            /// # Errors
            #[doc = concat!("A [`", stringify!($error), "`] naming the first defect of `text` and its byte offset when `text` is ", $refused, ".")]
            fn from_str(text: &str) -> Result<$type, $error> {
                $check(text).map(|()| $type::from_checked(text))
            }
        }

        impl ::core::fmt::Display for $type {
            fn fmt(&self, formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                ::core::fmt::Display::fmt(self.as_str(), formatter)
            }
        }

        impl AsRef<str> for $type {
            fn as_ref(&self) -> &str {
                self.as_str()
            }
        }

        impl PartialEq<str> for $type {
            fn eq(&self, other: &str) -> bool {
                self.as_str().eq_ignore_ascii_case(other)
            }
        }

        impl PartialEq<&str> for $type {
            fn eq(&self, other: &&str) -> bool {
                self.as_str().eq_ignore_ascii_case(other)
            }
        }

        impl PartialEq<$type> for str {
            fn eq(&self, other: &$type) -> bool {
                other.as_str().eq_ignore_ascii_case(self)
            }
        }

        impl PartialEq<$type> for &str {
            fn eq(&self, other: &$type) -> bool {
                other.as_str().eq_ignore_ascii_case(self)
            }
        }
    };
}

pub(crate) use subtag_value;
