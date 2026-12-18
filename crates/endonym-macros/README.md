<h1 align="center">endonym-macros</h1>

<p align="center">
  <strong>Compile-time checked BCP 47 language tags and language ranges for <a href="https://crates.io/crates/endonym">endonym</a>.</strong><br>
  Provides <code>tag!</code>, <code>basic_range!</code> and <code>extended_range!</code>, which parse their string literal with the grammar <code>endonym</code> uses at runtime and expand to a constant.
</p>

<p align="center">
  <a href="#overview">Overview</a> ·
  <a href="#usage">Usage</a> ·
  <a href="#licence">Licence</a>
</p>

<p align="center">
  <a href="https://crates.io/crates/endonym-macros"><img alt="crates.io" src="https://img.shields.io/crates/v/endonym-macros"></a>
  <a href="https://docs.rs/endonym-macros"><img alt="docs.rs" src="https://img.shields.io/docsrs/endonym-macros"></a>
  <a href="#licence"><img alt="licence: MIT OR Apache-2.0" src="https://img.shields.io/badge/licence-MIT%20OR%20Apache--2.0-blue"></a>
  <img alt="msrv: 1.89" src="https://img.shields.io/badge/msrv-1.89-orange">
</p>

<p align="center">
  <a href="https://github.com/mskvarc/endonym/actions/workflows/tests.yaml"><img alt="tests" src="https://github.com/mskvarc/endonym/actions/workflows/tests.yaml/badge.svg"></a>
  <a href="https://github.com/mskvarc/endonym/actions/workflows/clippy.yaml"><img alt="clippy" src="https://github.com/mskvarc/endonym/actions/workflows/clippy.yaml/badge.svg"></a>
  <a href="https://github.com/mskvarc/endonym/actions/workflows/deny.yaml"><img alt="deny" src="https://github.com/mskvarc/endonym/actions/workflows/deny.yaml/badge.svg"></a>
</p>

---

## Overview

A tag or a range written in the source is checked when the program compiles, and a malformed one fails the build with the parser's message. The constant can initialise `const` and `static` items, and nothing it expands to can fail at runtime.

## Usage

Depend on [endonym](https://crates.io/crates/endonym) with its `macros` feature rather than on this crate. `endonym` re-exports the three macros from its root, where they are documented with examples.

```sh
cargo add endonym --features macros
```

## Licence

Licensed under either of the [Apache License, Version 2.0](https://github.com/mskvarc/endonym/blob/main/LICENSE-APACHE.md) or the [MIT licence](https://github.com/mskvarc/endonym/blob/main/LICENSE-MIT.md), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
