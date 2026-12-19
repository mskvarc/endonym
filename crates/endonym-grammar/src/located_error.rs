//! The shape every error of the grammars shares, which names the first defect of a text, of a kind the grammar defines, and its byte offset.

/// Declares the error of one grammar. It holds the first defect of a text, of the kind `$kind`, and its byte offset, read through `offset` and `kind` and shown as "{kind} at byte {offset}".
///
/// The attributes before `pub struct` document the type, and `offset` documents what its offset counts from. Each capability after it adds a crate-private method:
///
/// - `moved_on`: `after`, which moves a defect found in a part of a text to its offset in the whole.
/// - `subtag_defects`: `malformed`, the error of a subtag that is malformed on its own, for a kind with the variants `EmptySubtag`, `InvalidCharacter` and `SubtagTooLong`.
macro_rules! located_error {
    ($(#[$attribute:meta])* pub struct $name:ident($kind:ident), offset: $offset:literal $(, $capability:ident)* $(,)?) => {
        $(#[$attribute])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub struct $name {
            #[doc = $offset]
            offset: usize,
            /// What the defect is.
            kind: $kind,
        }

        impl ::core::fmt::Display for $name {
            fn fmt(&self, formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                ::core::write!(formatter, "{} at byte {}", self.kind, self.offset)
            }
        }

        impl ::core::error::Error for $name {}

        impl $name {
            /// The defect `kind` at byte `offset`.
            pub(crate) const fn new(offset: usize, kind: $kind) -> $name {
                $name { offset, kind }
            }

            #[doc = $offset]
            #[must_use]
            pub const fn offset(&self) -> usize {
                self.offset
            }

            /// What the defect is.
            #[must_use]
            pub const fn kind(&self) -> $kind {
                self.kind
            }
        }

        $($crate::located_error::located_error!(@$capability $name $kind);)*
    };
    (@moved_on $name:ident $kind:ident) => {
        impl $name {
            /// The same defect, `base` bytes further on, so its offset counts from the start of the whole text instead of the part it was found in.
            pub(crate) const fn after(self, base: usize) -> $name {
                $name::new(self.offset.saturating_add(base), self.kind)
            }
        }
    };
    (@subtag_defects $name:ident $kind:ident) => {
        impl $name {
            /// The error of a subtag that is malformed on its own, at the offset the check reports it at.
            pub(crate) const fn malformed(offset: usize, defect: $crate::subtag::subtag_defect::SubtagDefect) -> $name {
                $name::new(
                    offset,
                    match defect {
                        $crate::subtag::subtag_defect::SubtagDefect::Empty => $kind::EmptySubtag,
                        $crate::subtag::subtag_defect::SubtagDefect::InvalidCharacter(character) => $kind::InvalidCharacter(character),
                        $crate::subtag::subtag_defect::SubtagDefect::TooLong => $kind::SubtagTooLong,
                    },
                )
            }
        }
    };
}

pub(crate) use located_error;
