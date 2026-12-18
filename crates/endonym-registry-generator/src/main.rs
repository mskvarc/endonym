//! Rewrites the bundled tables of `endonym` from the registry file when run with `cargo run -p endonym-registry-generator`.
//!
//! The generator reads the registry through `endonym` without its bundled tables, so it builds and runs even when a change to the record types leaves the checked-in tables unable to compile.

use anyhow::Context;
use endonym::registry::OwnedRegistry;
use endonym_registry_generator::{REGISTRY, generate, tables_directory};
use std::fs;

/// Loads the registry file compiled into the generator, generates every table from it, and writes each over its checked-in file; an error names the file that could not be loaded or written.
fn main() -> anyhow::Result<()> {
    let registry = OwnedRegistry::from_text(REGISTRY).context("loading data/language-subtag-registry.txt")?;
    let directory = tables_directory();
    for file in generate(&registry)? {
        let path = directory.join(file.name());
        fs::write(&path, file.contents()).with_context(|| format!("writing {}", path.display()))?;
    }
    Ok(())
}
