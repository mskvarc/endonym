# Registry updates

IANA updates the Language Subtag Registry several times a year. `endonym` bundles one version of it, from `data/language-subtag-registry.txt`, as static tables generated into `crates/endonym/src/registry/generated/`. This page describes how a newer registry reaches the bundled tables and the release that carries it.

A program does not have to wait for that release. `OwnedRegistry::from_text` loads the file IANA publishes at runtime, and every check that takes a registry works alike on it and on `BundledRegistry`.

## The registry workflow

The `registry` workflow (`.github/workflows/registry.yaml`) downloads the registry every Monday, and on demand from the Actions tab. When the download has a later File-Date than the bundled copy, it does steps 1 and 2 below and opens a draft pull request from the branch `registry/<File-Date>` that lists steps 3 to 5 as a checklist. A run that finds the bundled copy current, or a branch for that File-Date already, does nothing.

The job that downloads the file and runs the generator holds a read-only token. The job that pushes builds nothing, and takes the change only if it touches the data file and the generated tables alone.

A pull request opened with the workflow's own token starts no workflow, so the checks run once the maintainer pushes the commit that does steps 3 and 4. The workflow needs "Allow GitHub Actions to create and approve pull requests" under Settings, Actions, General, Workflow permissions.

## Refreshing the registry

1. Download the registry from `https://www.iana.org/assignments/language-subtag-registry/language-subtag-registry` and replace `data/language-subtag-registry.txt` with it byte for byte, without converting line ends or encoding.
2. Regenerate the tables with `cargo run -p endonym-registry-generator`. The generator loads the file with `OwnedRegistry::from_text`, so a file the loader refuses fails here, with the byte offset of the defect. Such a file means the registry format changed, and the loader is changed to read it before anything else is done.
3. Review the new and deprecated records, the new preferred values and the new Prefix fields in the generated tables. A new kind of value, such as a Prefix of several subtags before an extended language, can call for a change to canonical form or advice, which is made and released as a change of its own.
4. Update the File-Date in the crate documentation of `endonym` and of its `registry` namespace, the README, `docs/conformance.md`, the tests that check the bundled registry's date and records, and the canonical form benchmark in `crates/endonym/benches/speed/`.
5. Run every check of `CONTRIBUTING.md`.

## The drift test

`crates/endonym-registry-generator/tests/drift.rs` generates the tables from the data file and compares them byte for byte with the files under `crates/endonym/src/registry/generated/`. It runs with the workspace tests, so a data file that changes without its tables, or a hand edit of a generated file, fails the tests and names the tables that differ. `cargo run -p endonym-registry-generator` writes them. The generator depends on `endonym` without its bundled tables, so it builds even when they do not, and is a tool of the workspace that is not published.

## The release

A registry refresh is a patch release when it changes only the data and the generated tables, since no public item changes and every tag that was well-formed stays well-formed. The tag gives the new version, and the changelog generated from the commit says which File-Date the release bundles. A refresh that needs a code change, such as a new record type or a new reading of a field, is released by the rules for that change instead.

Validity and canonical form depend on the registry's date. A tag can become valid when its subtag is registered, and its canonical form can change when a subtag is deprecated in favour of another. A refresh therefore changes the answers of `validate`, `advise`, `canonical_form` and `extlang_form` for some tags, and a program that stores canonical forms should expect them to change with a registry update.
