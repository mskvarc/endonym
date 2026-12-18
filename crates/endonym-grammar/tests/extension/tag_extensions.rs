//! The extensions of a tag parsed by the tag grammar, as the extension grammars read them.

use endonym_grammar::tag::{ExtensionSplit, parse_language_tag};

/// The extensions of the tag `text`, which must be well-formed, each reporting its offset in `text`.
pub(crate) fn extensions(text: &str) -> anyhow::Result<ExtensionSplit<'_>> {
    let layout = parse_language_tag(text)?;
    Ok(ExtensionSplit::new(text, &layout))
}
