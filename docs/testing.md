# Testing

`endonym` has unit tests beside the code, integration tests per crate, property tests generated from the ABNF of the standards, compile tests of the builder and the macros, and fuzz targets. Benchmarks measure speed. This page gives the recipe for each, and `CONTRIBUTING.md` lists the checks a pull request must pass.

## Unit, integration and doc tests

Run every test of the workspace, doc tests included, with all features.

```sh
cargo test --workspace --all-features --locked
```

The doc examples of the registry use the bundled registry, and those of the README use the macros too, so the doc tests need every feature. `cargo test -p endonym --no-default-features --locked` runs the tests of the crate without features, which keeps the doc examples outside a feature free of one. The registry tests need the `bundled-registry` feature, which `--all-features` turns on, and `cargo test -p endonym --features bundled-registry --test registry` runs them alone.

## Property tests

Property tests use `proptest` and generate their input from the ABNF of RFC 5646, RFC 4647, RFC 6067 and RFC 6497 and the record-jar format of RFC 5646 section 3.1.1, with the generators each crate keeps in its tests. They run with the other tests. A failing case is printed shrunk to a short input. To run more cases than the default, set `PROPTEST_CASES`, as in `PROPTEST_CASES=10000 cargo test -p endonym-grammar --all-features`.

## Compile tests

The rejections that happen at compile time are `trybuild` cases, the builder's in `crates/endonym/tests/build` and the macros' in `crates/endonym/tests/macros`. Each failing case sits beside a `.stderr` file with the compiler output it expects. A toolchain, `bon` or `syn` update can change that output, so rewrite the files and review the difference.

```sh
TRYBUILD=overwrite cargo test -p endonym --all-features --test build --test macros
```

## Fuzzing

The fuzz targets live in `fuzz/`, a cargo workspace of its own that builds on nightly. Install the runner once with `cargo install --locked cargo-fuzz`.

| Target | What it checks |
| --- | --- |
| `language_tag` | that the grammar and every subtag validator never panic on any text, that an accepted layout lies within its text, and that an error offset is a character boundary |
| `tag_accessors` | every accessor and iterator of a parsed tag, its `-u-` and `-t-` extensions included, and the same accessors on the tag rebuilt from its layout's parts as the `tag!` expansion builds it |
| `forged_parts` | that every accessor, comparison, match, filter and lookup runs without a panic on tags and ranges built from arbitrary parts through the constructors the macro expansions call |
| `ranges` | range parsing, basic and extended filtering and lookup, against step-by-step readings of RFC 4647 sections 3.3.1, 3.3.2 and 3.4 |
| `record_jar` | any text read as a registry, through the record-jar grammar and `OwnedRegistry::from_text` |
| `canonical_form` | the canonical and extlang forms of every parsed tag against the bundled registry, and the tag built again from its parts |
| `differential` | `endonym`, `oxilangtag` 0.1.6 and `langtag` 1.1.0 agree on which texts are well-formed tags, except a text longer than 65,535 bytes, which only `endonym` refuses |

Run a target with a time limit and inputs of up to 256 bytes.

```sh
cargo +nightly fuzz run tag_accessors -- -max_total_time=600 -max_len=256
```

Before a release, run every target for ten minutes. Seed `record_jar` with short records of `data/language-subtag-registry.txt`, `canonical_form` with the registry's grandfathered and redundant tags and with tags of its deprecated subtags, and `differential` with the corpus of `language_tag`, which it reads as a second corpus directory.

```sh
cargo +nightly fuzz run differential fuzz/corpus/differential fuzz/corpus/language_tag -- -max_total_time=600 -max_len=256
```

A failing input is written to `fuzz/artifacts/<target>/`. Replay it with `cargo +nightly fuzz run <target> <file>`. Format the targets with `cargo +nightly fmt --all --manifest-path fuzz/Cargo.toml`.

## Benchmarks

The benchmarks are one `criterion` target of `endonym`, `crates/endonym/benches/speed`, which needs the `bundled-registry` feature. It measures `endonym`, with `langtag`, `oxilangtag` and `language-tags` run as a reference wherever they offer the same operation. The inputs are single tags, a corpus of 9353 tags spelled from the records of the bundled registry, the 34 well-formed examples of RFC 5646 Appendix A, and twelve tags with extensions. Before measuring, it prints how many tags of each input every crate accepts.

```sh
cargo bench -p endonym --features bundled-registry --bench speed
```

The groups are `parse/<input>`, `accessors/...`, `storage/parse/<tag>` and `storage/clone/<tag>` (the default `TagText`, `Box<str>`, `CompactString`, `String` and `&str` storages), `canonical-form/registry-corpus` and `matching` (lookup and filtering of 100 tags against priority lists of ten ranges). A regular expression after `--` selects groups, and a saved baseline measures a change.

```sh
cargo bench -p endonym --features bundled-registry --bench speed -- --save-baseline before '^parse/'
cargo bench -p endonym --features bundled-registry --bench speed -- --baseline before '^parse/'
```

Measure on a quiet machine, with nothing else running, and compare crates within one run.
