//! The fields of a `-t-` extension.

use crate::{
    extension::FieldSeparator,
    subtag::{ExtensionSubtag, Subtags},
};
use core::{
    fmt::{self, Debug, Formatter},
    iter::FusedIterator,
};
use endonym_grammar::extension::{FieldSpan, FieldSplit};

/// The fields of a `-t-` extension in written order (RFC 6497 section 2.2), each separator once.
///
/// ```
/// use endonym::{extension::FieldSeparator, tag::LanguageTag};
///
/// let tag = LanguageTag::parse("und-Cyrl-t-und-latn-M0-ungegn-2007")?;
/// let separators: Vec<FieldSeparator> = tag
///     .transformed_extension()?
///     .into_iter()
///     .flat_map(|transformed| transformed.fields())
///     .map(|field| field.separator())
///     .collect();
/// assert_eq!(separators, ["m0"]);
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone)]
pub struct Fields<'a> {
    /// The fields still to come, as the grammar reads them.
    split: FieldSplit<'a>,
}

/// One field of a `-t-` extension, made of its separator and the subtags after it (RFC 6497 section 2.2).
///
/// ```
/// use endonym::tag::LanguageTag;
///
/// let tag = LanguageTag::parse("ja-t-it-m0-xxx-v21a-2007")?;
/// let field = tag
///     .transformed_extension()?
///     .and_then(|transformed| transformed.fields().next())
///     .ok_or_else(|| anyhow::anyhow!("{tag} has a field"))?;
/// assert_eq!(field.separator(), "m0");
/// assert!(field.subtags().eq(["xxx", "v21a", "2007"]));
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Copy)]
pub struct Field<'a> {
    /// The letter and digit that open the field, held in lowercase, such as `m0`.
    separator: FieldSeparator,
    /// Where the field's subtags lie in the tag.
    span: FieldSpan<'a>,
}

// Shows the text, where a derive would show the parts it is read through.
impl Debug for Field<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "Field({:?})", self.as_str())
    }
}

impl fmt::Display for Field<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self.as_str(), formatter)
    }
}

impl<'a> Fields<'a> {
    /// The fields `split` reads.
    pub(crate) const fn new(split: FieldSplit<'a>) -> Fields<'a> {
        Fields { split }
    }
}

impl<'a> Iterator for Fields<'a> {
    type Item = Field<'a>;

    fn next(&mut self) -> Option<Field<'a>> {
        self.split.next().map(Field::new)
    }
}

impl FusedIterator for Fields<'_> {}

// Lists the fields still to come; a derive would show the grammar's reading of the text.
impl Debug for Fields<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.debug_list().entries(self.clone()).finish()
    }
}

impl<'a> Field<'a> {
    /// The field the grammar read as `span`.
    const fn new(span: FieldSpan<'a>) -> Field<'a> {
        Field {
            separator: FieldSeparator::from_checked(span.separator()),
            span,
        }
    }

    /// The letter and digit that open the field, in lowercase whatever their written case, such as `m0` in `M0-ungegn-2007`.
    #[must_use]
    pub const fn separator(&self) -> FieldSeparator {
        self.separator
    }

    /// The field from its separator through its last subtag, as written, such as `m0-ungegn-2007`.
    #[must_use]
    pub const fn as_str(&self) -> &'a str {
        self.span.as_str()
    }

    /// The subtags after the separator, in written order, whose order RFC 6497 section 2.2 makes significant; at least one.
    #[must_use]
    pub fn subtags(&self) -> Subtags<'a, ExtensionSubtag> {
        Subtags::new(self.span.subtags(), ExtensionSubtag::from_checked)
    }
}

#[cfg(test)]
mod tests {
    use crate::extension::{Field, Fields};
    use alloc::{
        string::{String, ToString},
        vec::Vec,
    };
    use endonym_grammar::{
        extension::parse_transformed_extension,
        tag::{ExtensionSplit, parse_language_tag},
    };

    #[test]
    fn each_field_has_its_separator_and_subtags_in_lowercase() -> anyhow::Result<()> {
        let tag = "en-t-it-M0-UNGEGN-2007-h0-hybrid";
        let span = parse_transformed_extension(ExtensionSplit::new(tag, &parse_language_tag(tag)?))?;
        let fields: Vec<(String, Vec<String>)> = span
            .into_iter()
            .flat_map(|span| Fields::new(span.fields()))
            .map(|field: Field<'_>| (field.separator().to_string(), field.subtags().map(|subtag| subtag.to_string()).collect()))
            .collect();
        assert_eq!(
            fields,
            [
                ("m0".to_string(), ["ungegn".to_string(), "2007".to_string()].to_vec()),
                ("h0".to_string(), ["hybrid".to_string()].to_vec())
            ]
        );
        Ok(())
    }
}
