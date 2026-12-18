//! The subtags one record of the registry registers, which are one subtag or a range.

/// The subtags a subtag record registers (RFC 5646 section 3.1.1), either one subtag, whose first and last are the same, or a range such as `qaa..qtz`, which holds every subtag of the same length from the first to the last in alphabetic or numeric order.
///
/// ```
/// use endonym::registry::{BundledRegistry, SubtagRegistry};
///
/// let registry = BundledRegistry;
/// let private_use = registry
///     .language("qab".parse()?)
///     .map(|record| record.subtags());
/// assert_eq!(
///     private_use.map(|subtags| subtags.first()),
///     Some("qaa".parse()?)
/// );
/// assert_eq!(
///     private_use.map(|subtags| subtags.last()),
///     Some("qtz".parse()?)
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SubtagRange<T> {
    /// The subtag that opens the range, or the one subtag of a record that registers one.
    first: T,
    /// The last subtag; the first again for a record of one subtag.
    last: T,
}

impl<T: Copy> SubtagRange<T> {
    /// The subtags from `first` to `last`, which have the same length and come in this order.
    pub(crate) const fn new(first: T, last: T) -> SubtagRange<T> {
        SubtagRange { first, last }
    }

    /// The first subtag of the range, or the one subtag.
    #[must_use]
    pub const fn first(&self) -> T {
        self.first
    }

    /// The last subtag of the range, or the one subtag.
    #[must_use]
    pub const fn last(&self) -> T {
        self.last
    }
}

#[cfg(test)]
mod tests {
    use crate::{registry::SubtagRange, subtag::Region, tag::ParseError};

    #[test]
    fn a_range_keeps_its_ends() -> Result<(), ParseError> {
        let range = SubtagRange::new("QM".parse::<Region>()?, "QZ".parse()?);
        assert_eq!((range.first().as_str(), range.last().as_str()), ("QM", "QZ"));
        Ok(())
    }
}
