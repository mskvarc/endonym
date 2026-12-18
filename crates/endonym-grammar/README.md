<h1 align="center">endonym-grammar</h1>

<p align="center">
  <strong>The BCP 47 grammar behind <a href="https://crates.io/crates/endonym">endonym</a>.</strong><br>
  Parses RFC 5646 language tags, RFC 4647 language ranges, the <code>-u-</code> extension of RFC 6067 and the <code>-t-</code> extension of RFC 6497, and the record-jar format of the IANA Language Subtag Registry. It is <code>no_std</code> without <code>alloc</code>.
</p>

<p align="center">
  <a href="#overview">Overview</a> ·
  <a href="#usage">Usage</a> ·
  <a href="#licence">Licence</a>
</p>

<p align="center">
  <a href="https://crates.io/crates/endonym-grammar"><img alt="crates.io" src="https://img.shields.io/crates/v/endonym-grammar"></a>
  <a href="https://docs.rs/endonym-grammar"><img alt="docs.rs" src="https://img.shields.io/docsrs/endonym-grammar"></a>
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

Every syntax [endonym](https://crates.io/crates/endonym) reads is parsed by this crate. It knows only syntax, and returns where each component of the text lies, which `endonym` turns into typed values.

## Usage

Depend on [endonym](https://crates.io/crates/endonym) rather than on this crate.

```sh
cargo add endonym
```

## Licence

Licensed under either of the [Apache License, Version 2.0](https://github.com/mskvarc/endonym/blob/main/LICENSE-APACHE.md) or the [MIT licence](https://github.com/mskvarc/endonym/blob/main/LICENSE-MIT.md), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
