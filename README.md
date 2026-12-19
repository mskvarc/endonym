<h1 align="center">endonym</h1>

<p align="center">
  <strong>BCP 47 language tags for Rust.</strong><br>
  Parses RFC 5646 tags, validates and canonicalizes them against the IANA Language Subtag Registry, reads the Unicode <code>-u-</code> and <code>-t-</code> extensions, and matches tags against RFC 4647 language ranges for <code>Accept-Language</code> negotiation. It is <code>no_std</code> and panic-free, with compile-time checked macros.
</p>

<p align="center">
  <a href="#overview">Overview</a> ·
  <a href="#usage">Usage</a> ·
  <a href="#features">Features</a> ·
  <a href="#scope">Scope</a> ·
  <a href="#licence">Licence</a>
</p>

<p align="center">
  <a href="https://crates.io/crates/endonym"><img alt="crates.io" src="https://img.shields.io/crates/v/endonym"></a>
  <a href="https://docs.rs/endonym"><img alt="docs.rs" src="https://img.shields.io/docsrs/endonym"></a>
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

A language tag names a human language or a locale, as in `en`, `de-CH-1901` or `zh-Hant-TW`, and is what the HTML `lang` attribute and the HTTP `Content-Language` header carry. BCP 47 defines how such tags are written (RFC 5646) and how a list of preferred languages, such as an `Accept-Language` header, selects among the languages some content is available in (RFC 4647). `endonym` implements both. It parses tags into typed parts, compares them as the standard requires, validates them against the IANA Language Subtag Registry, canonicalizes them, matches them against language ranges by filtering and lookup, and checks the tags and ranges written in a program's source when it compiles.

- Every well-formed tag of RFC 5646 of up to 65,535 bytes parses, grandfathered and private use tags included. Any other text is refused with the byte offset and the reason of its first defect. The `-u-` extension (RFC 6067) and the `-t-` extension (RFC 6497) are read through typed values.
- A tag keeps its text as written and where each of its components lies, so reading a component never parses again. `LanguageTag<&str>` borrows the text, and the default `LanguageTag` clones without allocating.
- No input makes any function panic. `unsafe` code is denied except in two functions, one that reads a subtag's ASCII bytes as text and one that views a `&str` as a `TagKey`, each allowing it by name with its reason. The crate is `no_std` with `alloc`.
- The IANA Language Subtag Registry of File-Date 2026-11-30 can be compiled in, and a newer one loads at runtime from the file IANA publishes.

## Usage

```sh
cargo add endonym
```

A tag is parsed into typed parts, and compares regardless of case, as RFC 5646 section 2.1.1 requires.

```rust
use endonym::tag::LanguageTag;

fn main() -> anyhow::Result<()> {
    let tag: LanguageTag = "sr-Latn-RS".parse()?;
    assert!(tag.language().is_some_and(|language| language == "sr"));
    assert!(tag.script().is_some_and(|script| script == "Latn"));
    assert!(tag.region().is_some_and(|region| region == "RS"));
    assert_eq!(tag, "SR-latn-rs");
    assert_eq!(String::from(tag), "sr-Latn-RS");

    let error = "en_GB".parse::<LanguageTag>().err();
    assert_eq!(error.map(|error| error.to_string()), Some(String::from("invalid character '_' at byte 2")));
    Ok(())
}
```

Text that only lives for a while, such as a header value, is borrowed rather than copied, and its error holds no text, so `?` passes it on.

```rust
use endonym::tag::LanguageTag;

fn region_of(header: &str) -> anyhow::Result<Option<String>> {
    let tag = LanguageTag::try_from(header)?;
    Ok(tag.region().map(|region| region.to_string()))
}

fn main() -> anyhow::Result<()> {
    assert_eq!(region_of("de-CH-1901")?.as_deref(), Some("CH"));
    Ok(())
}
```

A tag finds its entry in a map keyed by tags without allocating, whatever the case of either.

```rust
use endonym::tag::{LanguageTag, TagKey};
use std::collections::HashMap;

fn main() -> anyhow::Result<()> {
    let mut greetings: HashMap<LanguageTag, &str> = HashMap::new();
    greetings.insert("en-GB".parse()?, "Hello");
    assert_eq!(greetings.get(TagKey::new("EN-gb")), Some(&"Hello"));
    Ok(())
}
```

A priority list of language ranges selects among the available tags, by RFC 4647 lookup or filtering.

```rust
use endonym::{
    range::{BasicRange, ExtendedRange, LookupTrim, filter_extended, lookup},
    tag::LanguageTag,
};

fn main() -> anyhow::Result<()> {
    let available: [LanguageTag; 3] = ["de-AT".parse()?, "fr".parse()?, "de-Latn-DE".parse()?];

    let priority_list: [BasicRange; 2] = ["fr-CH".parse()?, "de".parse()?];
    let found = lookup(&priority_list, &available, LookupTrim::KeepAll);
    assert_eq!(found.map(|tag| tag.as_str()), Some("fr"));

    let german_in_germany: [ExtendedRange; 1] = ["de-*-DE".parse()?];
    let filtered: Vec<&str> = filter_extended(&german_in_germany, &available).map(|tag| tag.as_str()).collect();
    assert_eq!(filtered, ["de-Latn-DE"]);
    Ok(())
}
```

With the `macros` feature, tags and ranges written in the source are checked when the program compiles, and can initialise `const` and `static` items. A malformed one fails the build with the parser's message.

```rust
use endonym::{range::ExtendedRange, tag::LanguageTag};

const SERBIAN_IN_LATIN: LanguageTag<&str> = endonym::tag!("sr-Latn-RS");
const ANY_SERBIAN_IN_SERBIA: ExtendedRange<&str> = endonym::extended_range!("sr-*-RS");

fn main() {
    assert!(ANY_SERBIAN_IN_SERBIA.matches(&SERBIAN_IN_LATIN));
}
```

The `-u-` and `-t-` extensions are read when asked, since a well-formed tag can still break their grammars.

```rust
use endonym::tag::LanguageTag;

fn main() -> anyhow::Result<()> {
    let tag: LanguageTag = "ja-Latn-t-ja-u-ca-japanese".parse()?;
    let calendar = tag.unicode_extension()?.and_then(|unicode| unicode.keyword("ca".parse().ok()?));
    assert!(calendar.is_some_and(|keyword| keyword.types().eq(["japanese"])));
    let source = tag.transformed_extension()?.and_then(|transformed| transformed.source());
    assert!(source.is_some_and(|source| source.language() == "ja"));
    Ok(())
}
```

A tag is built from typed parts and written in the case RFC 5646 recommends.

```rust
use endonym::build::TagParts;

fn main() -> anyhow::Result<()> {
    let tag = TagParts::new("sr".parse()?)
        .script("latn".parse()?)
        .region("rs".parse()?)
        .to_tag()?;
    assert_eq!(tag.as_str(), "sr-Latn-RS");
    Ok(())
}
```

With the `bundled-registry` feature, a tag is checked against the IANA Language Subtag Registry and put into canonical form (RFC 5646 section 4.5), the `-u-` and `-t-` extensions in the order their own RFCs give.

```rust
use endonym::{
    registry::{BundledRegistry, canonical_form, validate},
    tag::LanguageTag,
};

fn main() -> anyhow::Result<()> {
    let registry = BundledRegistry;
    let tag: LanguageTag = "iw-IL".parse()?;
    assert!(validate(&registry, &tag).is_ok());
    assert_eq!(canonical_form(&registry, &tag)?.as_str(), "he-IL");

    let unregistered: LanguageTag = "xx-IL".parse()?;
    assert!(validate(&registry, &unregistered).is_err());
    Ok(())
}
```

## Features

No feature is on by default.

- `registry`: `OwnedRegistry`, which loads an IANA Language Subtag Registry from its text, and validity, advice, canonical form and extlang form against any registry. Its records carry dates but no free text.
- `bundled-registry`: the registry of File-Date 2026-11-30 compiled in as static tables, `BundledRegistry`; implies `registry`.
- `registry-descriptions`: the descriptions and comments of the registry's records too, which make up most of the bundled tables; implies `registry`.
- `macros`: `tag!`, `basic_range!` and `extended_range!`, checked at compile time.
- `serde`: a tag or a range serialises as its text and deserialises through the parser, borrowing the input when its storage is `&str`. A subtag value serialises as its text in the case RFC 5646 recommends.

`endonym` needs Rust 1.89 or later.

## Scope

The crate reads the language tags of RFC 5646, the language ranges and matching of RFC 4647, the `-u-` extension of RFC 6067, the `-t-` extension of RFC 6497 and the IANA Language Subtag Registry, and follows the text of these standards. Where a standard leaves a reading open, [docs/conformance.md](https://github.com/mskvarc/endonym/blob/main/docs/conformance.md) records the one the crate takes. The crate carries no locale data, such as likely subtags, display names and parent locales. Those come from CLDR and belong in a locale library. The quality values of an `Accept-Language` header belong to HTTP, so the caller orders a priority list before matching it.

## Documentation

The API reference is on [docs.rs](https://docs.rs/endonym). The [contributing guide](https://github.com/mskvarc/endonym/blob/main/CONTRIBUTING.md) covers the setup and the checks a pull request passes, and [docs/testing.md](https://github.com/mskvarc/endonym/blob/main/docs/testing.md) the tests, fuzz targets and benchmarks.

The other two crates of this repository are `endonym-grammar`, the grammar every syntax is parsed with, and `endonym-macros`, the macros `endonym` re-exports. Depend on `endonym` alone.

## Community

Report bugs and suggest features in [issues](https://github.com/mskvarc/endonym/issues), and ask questions in [discussions](https://github.com/mskvarc/endonym/discussions). Everyone taking part follows the [Code of Conduct](https://github.com/mskvarc/endonym/blob/main/CODE_OF_CONDUCT.md).

## Licence

Licensed under either of the [Apache License, Version 2.0](https://github.com/mskvarc/endonym/blob/main/LICENSE-APACHE.md) or the [MIT licence](https://github.com/mskvarc/endonym/blob/main/LICENSE-MIT.md), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
