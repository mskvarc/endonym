# Contributing to endonym

Thank you for helping improve `endonym`. This guide explains how to report a problem, set up the project, and get a change merged.

By taking part you agree to follow the [Code of Conduct](CODE_OF_CONDUCT.md). To report a security issue, follow the [security policy](SECURITY.md) and do not open a public issue.

## Project Principles

Every review comes back to these, so read them before you write code.

- The crates implement BCP 47 as RFC 5646 (language tags), RFC 4647 (language ranges and matching), RFC 6067 and RFC 6497 (the `-u-` and `-t-` extensions) and the IANA Language Subtag Registry (validity and canonical form) define it. A change to tag behaviour cites the RFC section that justifies it.
- Every public item is a SemVer commitment.
- Every syntax the crates read is parsed by the winnow grammar in `endonym-grammar`, and nowhere else.
- The crates have no panic a caller can reach and no global state. `unsafe_code` is denied, and an `unsafe` block sits alone in the smallest function that needs it, which carries `#[expect(unsafe_code, reason = "...")]` and a comment saying why the block is sound. `endonym` and `endonym-grammar` are `no_std`.

## Reporting a Bug

Open an issue with:

- the crate version and the Cargo features you enabled
- a minimal code sample that reproduces the problem
- what you expected and what happened
- if the crate disagrees with a standard, the section and the text that says so

If another library reads a tag differently, check the standard first. The crate follows the standard, not other implementations.

## Proposing a Change

Open a pull request directly for a bug fix or a documentation fix.

Open an issue first for new functionality, a new public item, a new dependency or a breaking change, so the design is agreed before the code is written.

## Setting Up

The toolchain is pinned in `rust-toolchain.toml`, and `rustup` installs it on first use. Formatting needs nightly `rustfmt`, because `rustfmt.toml` uses unstable import options. The MSRV check needs Rust 1.89.0, the `rust-version` in `Cargo.toml`, and the `no_std` check needs the `thumbv7em-none-eabihf` target. The other checks need three tools.

```sh
rustup toolchain install nightly --profile minimal --component rustfmt
rustup toolchain install 1.89.0 --profile minimal
rustup target add thumbv7em-none-eabihf
cargo install --locked taplo-cli cargo-deny cargo-machete
```

## Before You Open a Pull Request

Each check below runs in CI and must pass with no warnings.

| Check | Command |
| --- | --- |
| Format | `cargo +nightly fmt --all --check`, and again with `--manifest-path fuzz/Cargo.toml` and with `--manifest-path crates/endonym/examples/axum/Cargo.toml`, which are workspaces of their own |
| TOML format | `taplo fmt --check` |
| Clippy | `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` |
| Clippy per feature | `cargo clippy --workspace --exclude endonym-registry-generator --all-targets --no-default-features --features "<name>" --locked -- -D warnings`, once with no feature and once for each feature. The registry generator always enables `registry-descriptions`, so it is left out |
| MSRV | `cargo +1.89.0 check --package endonym --package endonym-grammar --package endonym-macros --no-default-features --locked`, and `cargo +1.89.0 check --workspace --all-features --locked` |
| Fuzz targets | `cargo +nightly clippy --manifest-path fuzz/Cargo.toml --bins --locked -- -D warnings`, under a copy of the workspace lints |
| `no_std` | `cargo check --package endonym --package endonym-grammar --target thumbv7em-none-eabihf --all-features --locked` |
| Tests | `cargo test --workspace --all-features --locked`, and `cargo test --package endonym --no-default-features --locked` |
| Examples | `cargo run --package endonym --all-features --locked --example NAME` for each file in `crates/endonym/examples/` |
| The `axum` example | `cargo clippy --manifest-path crates/endonym/examples/axum/Cargo.toml --all-targets --locked -- -D warnings`, and `cargo test --manifest-path crates/endonym/examples/axum/Cargo.toml --locked` |
| Rustdoc | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked`, then, with the same `RUSTDOCFLAGS`, `cargo doc --package endonym --no-deps --no-default-features --features "<name>" --locked` once with no feature and once for each feature, so a link to an item behind a feature resolves without it |
| Licences, advisories, bans and sources | `cargo deny check` |
| Unused dependencies | `cargo machete --with-metadata` |

The lint levels in `Cargo.toml`, `clippy.toml`, `rustfmt.toml`, `.taplo.toml` and `deny.toml` are project policy. Fix the code, not the lint. Do not lower a level or add `#[allow(...)]` or `#[expect(...)]`. If you think a lint is wrong for one specific case, say why in the pull request.

## Tests

- Every module has tests, serde code and builders included.
- Every behaviour a standard defines is tested against that standard's own examples where it gives them, with the section cited.
- Every rejection the parser or a builder promises has a test that matches on the error variant. A rejection at compile time is a `trybuild` case, whose expected compiler output sits beside it in a `.stderr` file. After a toolchain or dependency update changes that output, rewrite the files with `TRYBUILD=overwrite cargo test -p endonym --all-features --test macros` and review the difference.
- The examples in the README run as documentation tests, but only with `--all-features`.
- The property tests generate their input from the grammars of the standards. `PROPTEST_CASES=10000 cargo test -p endonym-grammar --all-features` runs more cases than the default.
- The fuzz targets live in `fuzz/`, a cargo workspace of its own that builds on nightly. They need `cargo install --locked cargo-fuzz`, and `cargo +nightly fuzz run ranges -- -max_total_time=300 -max_len=256` runs one of them for five minutes. The targets are `language_tag`, `tag_accessors`, `forged_parts`, `ranges`, `record_jar`, `canonical_form` and `differential`. A change to the grammar runs those that it reaches.
- The benchmarks are in `crates/endonym/benches/speed`. A change meant to make something faster shows them before and after it. Run `cargo bench -p endonym --features bundled-registry --bench speed -- --save-baseline before` first, and the same with `--baseline before` after the change.
- A change to what the crates read, compare or write also updates [how `endonym` follows its standards](docs/standards.md). Where a standard leaves a reading open, that page has the one the code takes.

## Registry Tables

The registry in `endonym` is generated from `data/language-subtag-registry.txt` into the static tables under `crates/endonym/src/registry/generated/`, which are never edited by hand. The drift test of `cargo test -p endonym-registry-generator` fails when the tables differ from what the data file generates.

The `registry` workflow looks for a newer registry every Monday and opens a draft pull request for it. To finish that pull request, or to do the same by hand, follow these steps.

1. Replace `data/language-subtag-registry.txt` with the [file of IANA](https://www.iana.org/assignments/language-subtag-registry/language-subtag-registry), byte for byte.
2. Run `cargo run -p endonym-registry-generator`, which writes the tables. It builds without them, so it also runs when the old tables no longer compile. If it refuses the file, the format has changed, and the loader has to learn it first.
3. Review the new and deprecated records, the new preferred values and the new Prefix fields. A new kind of value can call for a change to the canonical form or the advice, which is a change of its own.
4. Replace the old date in the README, in the documentation of `endonym` and its `registry` module, in the tests and in the benchmark of the canonical form.
5. Run the checks above.

An update that only changes the data is a patch release.

## Dependencies

- Before writing new functionality, look for a well-maintained crate that already does it.
- Every downstream build pays for a dependency. Prefer small dependency trees, and put a heavy dependency behind a Cargo feature. When a dependency's default features pull in something the crate doesn't use, or `std`, set `default-features = false` and list only the features it needs.
- Declare full versions (`1.2.3`, never `1` or `1.2`) and no range operators. Keep every dependency table in alphabetical order.
- The three published crates depend on each other's exact version (`=0.3.0` in `[workspace.dependencies]`), because `endonym` calls hidden constructors of the grammar and the macros expand to hidden constructors of `endonym`. They are released together, so a version bump changes `[workspace.package]` and the three pins in one commit.
- Name a feature in kebab-case after what it enables, and enable optional dependencies with `dep:`.
- `Cargo.lock` is committed, and CI builds with `--locked`.

## Commits

Commit messages follow [Conventional Commits](https://www.conventionalcommits.org), written in lowercase. The types are `feat`, `fix`, `perf`, `refactor`, `docs`, `test`, `style`, `build`, `ci` and `chore`. Mark a breaking change with `!`, as in `feat(tag)!: rename the canonical form method`.

The changelog is generated from commit messages with `git-cliff`, and a commit that does not follow the format is left out of it.

## Pull Requests

- Keep a pull request to one concern.
- A change to an API updates every caller in the same pull request, and nothing is kept around for compatibility.

## Licence

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed under the [Apache License, Version 2.0](LICENSE-APACHE.md) and the [MIT licence](LICENSE-MIT.md), without any additional terms or conditions.
