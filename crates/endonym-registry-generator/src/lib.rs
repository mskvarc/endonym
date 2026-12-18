//! Writes the static tables of `endonym`'s bundled registry from an IANA Language Subtag Registry loaded as an [`OwnedRegistry`].
//!
//! The tables hold each record as a row the `endonym` record types decode in a `const fn`, in the order lookups search them, with the layout of every tag computed here by the grammar so that no tag is parsed at runtime. The binary of this crate rewrites the checked-in tables, and its drift test compares them with the tables the data file generates.

mod row;
mod table;

use endonym::{
    registry::{OwnedRegistry, SubtagRegistry},
    tag::{LanguageTag, ParseError},
};
use std::{
    fmt,
    path::{Path, PathBuf},
};
use thiserror::Error;

/// The IANA Language Subtag Registry the bundled tables are generated from, compiled into the generator.
pub const REGISTRY: &str = include_str!("../../../data/language-subtag-registry.txt");

/// The directory of `endonym` the bundled tables are written to.
#[must_use]
pub fn tables_directory() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../endonym/src/registry/generated")
}

/// One generated file, with its name in the directory of the bundled tables and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedFile {
    /// The file name, such as `languages.rs`.
    name: &'static str,
    /// The Rust source of the table, ready to write over the checked-in file.
    contents: String,
}

impl GeneratedFile {
    /// The file `name` holding `contents`.
    pub(crate) const fn new(name: &'static str, contents: String) -> GeneratedFile {
        GeneratedFile { name, contents }
    }

    /// The file name, such as `languages.rs`.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// The Rust source of the table, ready to write over the checked-in file.
    #[must_use]
    pub const fn contents(&self) -> &str {
        self.contents.as_str()
    }
}

/// Why the tables of a registry could not be generated.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum GenerateError {
    /// A tag of the registry does not parse again, so no layout can be written for it.
    #[error("tag `{tag}` does not parse")]
    Tag {
        /// The registry tag whose own text the grammar refuses, as the registry spells it.
        tag: LanguageTag,
        /// Why it does not parse.
        #[source]
        source: ParseError,
    },
    /// A tag of the registry repeats a variant or a singleton, which a table row cannot spell.
    #[error("tag `{0}` repeats a variant or a singleton")]
    RepeatedSubtag(LanguageTag),
    /// Writing the text of a table failed.
    #[error("writing a table failed")]
    Format(#[from] fmt::Error),
}

/// The table files of `registry`, its `File-Date` first and then the records of each type.
///
/// # Errors
///
/// A [`GenerateError`] when a tag of the registry has no layout a table can hold, or a table cannot be written.
pub fn generate(registry: &OwnedRegistry) -> Result<Vec<GeneratedFile>, GenerateError> {
    let file_date = registry.file_date();
    Ok(Vec::from([
        table::file_date(file_date)?,
        table::languages(file_date, registry.languages())?,
        table::extlangs(file_date, registry.extlangs())?,
        table::scripts(file_date, registry.scripts())?,
        table::regions(file_date, registry.regions())?,
        table::variants(file_date, registry.variants())?,
        table::whole_tags(file_date, registry.whole_tags())?,
    ]))
}
