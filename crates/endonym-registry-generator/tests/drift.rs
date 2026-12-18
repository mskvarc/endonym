//! The bundled tables of `endonym` equal, byte for byte, the tables the registry file generates.

use endonym::registry::OwnedRegistry;
use endonym_registry_generator::{REGISTRY, generate, tables_directory};
use std::fs;

#[test]
fn the_bundled_tables_are_the_tables_the_registry_file_generates() -> anyhow::Result<()> {
    let registry = OwnedRegistry::from_text(REGISTRY)?;
    let directory = tables_directory();
    let mut drifted = Vec::new();
    for file in generate(&registry)? {
        if fs::read_to_string(directory.join(file.name()))? != file.contents() {
            drifted.push(file.name());
        }
    }
    assert!(
        drifted.is_empty(),
        "the tables {drifted:?} differ from the registry file; regenerate them with `cargo run -p endonym-registry-generator`"
    );
    Ok(())
}
