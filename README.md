# `endonym`

`endonym` reads, checks, compares and matches language tags. Such a tag names a language, as in `en`, `pt-BR` or `zh-Hant-TW`. You find them in the `lang` attribute of HTML and in the HTTP header `Accept-Language`, and BCP 47 says how they are written.

It can check a tag against the registry of IANA, which lists the languages, scripts and regions. It can also find the best translation for a reader. `endonym` works without the standard library but needs an allocator. By default it brings in three other crates, and no input makes a function panic.

<!-- badges: alloc crate/endonym rfc/5646 rfc/4647 rfc/6067 rfc/6497 -->

<p>
  <a href="https://crates.io/crates/endonym"><img alt="latest version on crates.io" src="https://img.shields.io/crates/v/endonym?style=plastic&amp;labelColor=14284c&amp;label=crates.io&amp;color=005fb9"></a>
  <a href="https://docs.rs/endonym"><img alt="documentation on docs.rs" src="https://img.shields.io/static/v1?style=plastic&amp;labelColor=14284c&amp;label=docs&amp;message=docs.rs&amp;color=005fb9"></a>
  <a href="#licence"><img alt="licence" src="https://img.shields.io/crates/l/endonym?style=plastic&amp;labelColor=14284c&amp;label=licence&amp;color=1f7a37"></a>
  <a href="#stability"><img alt="oldest supported rust version" src="https://img.shields.io/crates/msrv/endonym?style=plastic&amp;labelColor=14284c&amp;label=rust&amp;color=b45309"></a>
  <a href="#features"><img alt="supports no_std + alloc" src="https://img.shields.io/static/v1?style=plastic&amp;labelColor=14284c&amp;label=supports&amp;message=no_std+%2B+alloc&amp;color=b45309"></a>
  <br>
  <a href="https://github.com/mskvarc/endonym/actions/workflows/tests.yaml?query=branch%3Amain"><img alt="tests" src="https://img.shields.io/github/actions/workflow/status/mskvarc/endonym/tests.yaml?style=plastic&amp;labelColor=14284c&amp;branch=main&amp;event=push&amp;label=tests"></a>
  <a href="https://www.rfc-editor.org/rfc/rfc5646"><img alt="implements rfc 5646" src="https://img.shields.io/static/v1?style=plastic&amp;labelColor=14284c&amp;label=rfc&amp;message=5646&amp;color=6f42c1"></a>
  <a href="https://www.rfc-editor.org/rfc/rfc4647"><img alt="implements rfc 4647" src="https://img.shields.io/static/v1?style=plastic&amp;labelColor=14284c&amp;label=rfc&amp;message=4647&amp;color=6f42c1"></a>
  <a href="https://www.rfc-editor.org/rfc/rfc6067"><img alt="implements rfc 6067" src="https://img.shields.io/static/v1?style=plastic&amp;labelColor=14284c&amp;label=rfc&amp;message=6067&amp;color=6f42c1"></a>
  <a href="https://www.rfc-editor.org/rfc/rfc6497"><img alt="implements rfc 6497" src="https://img.shields.io/static/v1?style=plastic&amp;labelColor=14284c&amp;label=rfc&amp;message=6497&amp;color=6f42c1"></a>
</p>

**Use** &nbsp;[Getting&nbsp;started](#getting-started) · [Store](#choose-how-a-tag-is-stored) · [Find&nbsp;a&nbsp;translation](#find-the-best-translation) · [Filter](#filter-a-list) · [Compare](#compare) · [Check](#check-a-tag-against-the-registry) · [Canonical&nbsp;form](#get-the-canonical-form) · [Extensions](#read-the-extensions) · [Build](#build-a-tag) · [Literals](#check-literals-when-you-compile) · [Examples](#complete-examples)<br>
**Details** &nbsp;[Where&nbsp;it&nbsp;fits](#where-it-fits) · [Comparison](#comparison) · [Standards](#standards) · [Features](#features) · [Stability](#stability) · [Correctness](#correctness)<br>
**Project** &nbsp;[Attribution](#attribution) · [Community](#community) · [Licence](#licence)

## What is in a language tag

These are the parts of `sr-Latn-RS-ekavsk-u-hc-h23-x-shop`. Only the language is required, except in a tag that is private as a whole, such as `x-shop`.

| Part | What it is |
|---|---|
| `sr` | The language, here Serbian |
| `Latn` | The script. Serbian is written in Latin and in Cyrillic letters |
| `RS` | The region, which is often a country |
| `ekavsk` | A variant, here a way to pronounce Serbian |
| `u-hc-h23` | An extension, here with a setting for the 24-hour clock |
| `x-shop` | A private part, which only means something to you |

## Getting started

```bash
cargo add endonym
```

Parse a text, and then ask for the parts that you need. You can compare a part with a string.

```rust
use endonym::tag::{LanguageTag, ParseError};

fn main() -> Result<(), ParseError> {
    let tag: LanguageTag = "pt-BR".parse()?;
    assert!(tag.language().is_some_and(|language| language == "pt"));
    assert!(tag.region().is_some_and(|region| region == "BR"));
    assert!(tag.script().is_none());

    // Upper and lower case mean the same.
    assert_eq!(tag, "PT-br");

    let error = "pt_BR".parse::<LanguageTag>().err();
    assert_eq!(
        error.map(|error| error.to_string()).as_deref(),
        Some("invalid character '_' at byte 2")
    );
    Ok(())
}
```

The full API is on [docs.rs](https://docs.rs/endonym). There are also [complete examples](#complete-examples) for tasks that need more than one call.

## Usage

### Choose how a tag is stored

A plain `LanguageTag` owns its text. It doesn't allocate for up to 23 bytes, and cloning one never allocates. `LanguageTag<&str>` borrows the text, which suits a header or another text that you only read once. Other types that hold a string work too, such as `Arc<str>`.

```rust
use endonym::tag::{LanguageTag, ParseError};
use std::sync::Arc;

fn main() -> Result<(), ParseError> {
    let borrowed = LanguageTag::try_from("de-CH")?;
    let owned: LanguageTag = borrowed.to_owned_tag();
    let shared: LanguageTag<Arc<str>> = borrowed.into_storage();
    assert_eq!(shared, owned);

    // If a `String` isn't a tag, the error gives it back.
    let error = LanguageTag::try_from(String::from("de_CH")).err();
    assert_eq!(
        error.map(|error| error.into_input()).as_deref(),
        Some("de_CH")
    );
    Ok(())
}
```

Changing the storage doesn't parse the text again.

### Find the best translation

A `BasicRange` is a language that the reader asks for, such as `fr-CH`. Put the ranges in the order in which the reader prefers them. If no translation has exactly this tag, `lookup` drops the last part and tries again, so this reader gets `fr`.

```rust
use endonym::{
    range::{BasicRange, LookupTrim, lookup},
    tag::LanguageTag,
};
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let translations: [LanguageTag; 3] =
        ["en".parse()?, "de-AT".parse()?, "fr".parse()?];
    let reader: [BasicRange; 2] = ["fr-CH".parse()?, "en".parse()?];

    let found = lookup(&reader, &translations, LookupTrim::KeepAll);
    assert!(found.is_some_and(|tag| tag == "fr"));
    Ok(())
}
```

If nothing fits, you get `None` and pick your default. `lookup` never adds a part, so a reader who wants `de` doesn't get `de-AT` here. `LookupTrim::KeepAll` also compares extensions. The other choice, `DropExtensionsAndPrivateUse`, ignores them.

### Filter a list

`filter_basic` returns every tag that starts with one of the ranges, for example for a list of videos. An `ExtendedRange` also matches when the tag has other parts between those of the range. So `de-DE` matches `de-Latn-DE` there, and `*` stands for any language.

```rust
use endonym::{
    range::{BasicRange, ExtendedRange, filter_basic},
    tag::LanguageTag,
};
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let videos: [LanguageTag; 3] =
        ["de-AT".parse()?, "en".parse()?, "de-Latn-DE".parse()?];
    let german: [BasicRange; 1] = ["de".parse()?];
    let found: Vec<_> = filter_basic(&german, &videos).collect();
    assert_eq!(found, ["de-AT", "de-Latn-DE"]);

    let in_germany: ExtendedRange = "*-DE".parse()?;
    assert!(in_germany.matches(&"de-Latn-DE".parse::<LanguageTag>()?));
    Ok(())
}
```

`filter_extended` goes through a list with ranges of this kind.

### Compare

`==` ignores upper and lower case and nothing else. To treat an old and a new spelling as equal, compare the [canonical forms](#get-the-canonical-form).

| Two tags that differ in | `==` | Canonical forms |
|---|---|---|
| the case, such as `en-GB` and `EN-gb` | equal | equal |
| an old code, such as `iw` and `he` | different | equal |
| the order of their extensions | different | equal |
| a script that isn't needed, such as `en-Latn` and `en` | different | different |

As the key of a map, a tag compares like `==`. With a `TagKey`, you can look it up by a string, and nothing is parsed or allocated.

```rust
use endonym::tag::{LanguageTag, ParseError, TagKey};
use std::collections::HashMap;

fn main() -> Result<(), ParseError> {
    let mut greetings: HashMap<LanguageTag, &str> = HashMap::new();
    greetings.insert("en-GB".parse()?, "Hello");
    assert_eq!(greetings.get(TagKey::new("EN-gb")), Some(&"Hello"));
    Ok(())
}
```

### Check a tag against the registry

`parse` only checks how a tag is written, so it accepts `en-UK`. The code for the United Kingdom is `GB`, and `validate` finds such mistakes. `advise` tells you what the standard recommends against in a valid tag, such as an old code. Both need a registry, and the one that the `bundled-registry` feature adds is from 30 November 2026.

```rust
use endonym::{
    registry::{BundledRegistry, advise, validate},
    tag::LanguageTag,
};
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let tag: LanguageTag = "en-UK".parse()?;
    let error = validate(&BundledRegistry, &tag).err();
    assert_eq!(
        error.map(|error| error.to_string()).as_deref(),
        Some("region subtag `UK` at byte 3 is not in the registry")
    );

    // `iw` is the old code for Hebrew.
    let old: LanguageTag = "iw".parse()?;
    assert!(validate(&BundledRegistry, &old).is_ok());
    assert_eq!(advise(&BundledRegistry, &old)?.len(), 1);
    Ok(())
}
```

If you need a newer registry, [load the file](https://github.com/mskvarc/endonym/blob/main/crates/endonym/examples/newer_registry.rs) that IANA publishes.

### Get the canonical form

`canonical_form` replaces old codes with the ones to use now, and writes the usual case. Use it for tags that you store, count or send to other programs.

```rust
use endonym::{
    registry::{BundledRegistry, canonical_form},
    tag::LanguageTag,
};
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    for (tag, canonical) in [
        ("IW-il", "he-IL"),
        ("zh-yue-HK", "yue-HK"),
        ("i-klingon", "tlh"),
    ] {
        let tag: LanguageTag = tag.parse()?;
        let form = canonical_form(&BundledRegistry, &tag)?;
        assert_eq!(form.as_str(), canonical);
    }

    // This only changes the case.
    let tag: LanguageTag = "EN-gb".parse()?;
    assert_eq!(tag.canonical_case().to_string(), "en-GB");
    Ok(())
}
```

`canonical_case()` works without a registry, and so without any feature.

### Read the extensions

The extension `u` has settings such as the calendar or the sort order. The extension `t` says which language a text was translated or transcribed from. They have rules of their own, so reading one can return an error for a tag that `parse` accepts.

```rust
use endonym::tag::LanguageTag;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let tag: LanguageTag = "ja-Latn-t-ja-u-ca-japanese".parse()?;

    let settings = tag.unicode_extension()?.ok_or("no settings")?;
    let calendar = settings.keyword("ca".parse()?).ok_or("no calendar")?;
    assert!(calendar.types().eq(["japanese"]));

    let origin = tag.transformed_extension()?.ok_or("no origin")?;
    assert!(origin.source().is_some_and(|source| source.language() == "ja"));
    Ok(())
}
```

### Build a tag

`TagParts` puts a tag together. Each part has a type of its own, so you can't mix up a script and a region.

```rust
use endonym::build::TagParts;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let tag = TagParts::new("sr".parse()?)
        .script("latn".parse()?)
        .region("rs".parse()?)
        .to_tag()?;
    assert_eq!(tag.as_str(), "sr-Latn-RS");
    Ok(())
}
```

To change one part of a tag, [pass its other parts on](https://github.com/mskvarc/endonym/blob/main/crates/endonym/examples/change_a_part.rs).

### Check literals when you compile

With the `macros` feature, `tag!` checks how a tag is written when you compile, and a mistake stops the build. It doesn't look in the registry, so `en-UK` compiles. The macros `basic_range!` and `extended_range!` do the same for ranges.

```rust
use endonym::{
    range::ExtendedRange,
    tag::LanguageTag,
};

const SERBIAN: LanguageTag<&str> = endonym::tag!("sr-Latn-RS");
const IN_SERBIA: ExtendedRange<&str> = endonym::extended_range!("*-RS");

fn main() {
    assert!(IN_SERBIA.matches(&SERBIAN));
}
```

### Complete examples

Each of these programs answers one question and points out a mistake that is easy to make. In a clone of the repository, `cargo run -p endonym --all-features --example lookup_or_filter` runs the first one.

- [Find the best translation, or everything in a language](https://github.com/mskvarc/endonym/blob/main/crates/endonym/examples/lookup_or_filter.rs)
- [Keep texts in a map and find the one for a language](https://github.com/mskvarc/endonym/blob/main/crates/endonym/examples/map_key.rs)
- [Tell someone what is wrong with the tag they typed](https://github.com/mskvarc/endonym/blob/main/crates/endonym/examples/explain_tag.rs)
- [Store tags so that old and new codes have one spelling](https://github.com/mskvarc/endonym/blob/main/crates/endonym/examples/one_spelling.rs)
- [Change the region of a tag and keep the rest](https://github.com/mskvarc/endonym/blob/main/crates/endonym/examples/change_a_part.rs)
- [Read the calendar that a reader asks for](https://github.com/mskvarc/endonym/blob/main/crates/endonym/examples/reader_settings.rs)
- [Use a newer registry than the one in the crate](https://github.com/mskvarc/endonym/blob/main/crates/endonym/examples/newer_registry.rs)
- [Read tags from JSON](https://github.com/mskvarc/endonym/blob/main/crates/endonym/examples/read_json.rs)

There is also a small [service for `axum`](https://github.com/mskvarc/endonym/tree/main/crates/endonym/examples/axum) that reads `Accept-Language` and answers in the language of the reader.

## Where it fits

`endonym` is a good fit in these cases.

- You pick a translation or filter a list by the rules of RFC 4647, which HTTP refers to for `Accept-Language`.
- You have to know whether a language or a region is registered, and the list has to be up to date.
- You store or compare tags from many sources, and some of them use old codes.
- You tell people what is wrong with their tag. The error says at which byte the mistake is, and why.

Something else is a better fit in these.

- You need the script that `zh-TW` is usually written in, or formats for dates and numbers. Use [`icu_locale`](https://crates.io/crates/icu_locale) and the other crates of ICU4X, which have this data.
- You only check how tags are written and read their parts. [`oxilangtag`](https://crates.io/crates/oxilangtag) does that, and by default it has no dependencies.
- A reader who wants `en` should get `en-GB` if there is nothing else. Lookup by RFC 4647 doesn't do that. [`fluent-langneg`](https://crates.io/crates/fluent-langneg) does.

## Comparison

These crates also read the tags of RFC 5646. The versions are [`langtag`](https://crates.io/crates/langtag) 1.1.0, `oxilangtag` 0.1.6 and [`language-tags`](https://crates.io/crates/language-tags) 0.3.2.

| | `endonym` | `langtag` | `oxilangtag` | `language-tags` |
|---|---|---|---|---|
| The text `EN-gb` | kept, or `en-GB` with `canonical_case` | kept | kept, or `en-GB` with `parse_and_normalize` | becomes `en-GB` |
| `==` ignores the case | yes | yes | no | yes |
| An error names | the byte and the reason | the text | the reason | the reason |
| Registry | November 2026, or one that you load | none | none | 2021 |
| Canonical form of `iw` | `he` | none | none | `he` |
| Matching | filtering and lookup with a list of ranges | none | none | one range with one tag |
| Extensions `u` and `t` | read by their own rules | as text | as text | as text |
| Checked when you compile | tags and ranges | tags | no | no |

## Standards

| Standard | What `endonym` covers |
|---|---|
| [RFC&nbsp;5646](https://www.rfc-editor.org/rfc/rfc5646) | Language tags, their validity and canonical form, and the registry |
| [RFC&nbsp;4647](https://www.rfc-editor.org/rfc/rfc4647) | Language ranges, filtering and lookup |
| [RFC&nbsp;6067](https://www.rfc-editor.org/rfc/rfc6067) | The extension `u` for settings |
| [RFC&nbsp;6497](https://www.rfc-editor.org/rfc/rfc6497) | The extension `t` for the origin of a text |
| [UTS&nbsp;35](https://www.unicode.org/reports/tr35/) | Only the form of a key in the extension `u` |

The first two are BCP&nbsp;47. Tags and ranges are in the modules `tag` and `range`, and the others are `registry` and `extension`. `subtag` has the types of the parts, and `build` is for new tags. `endonym` doesn't know which settings and values exist in `u` and `t`, because that is in the data of Unicode.

Parsers differ on unusual tags. The [details for each rule](https://github.com/mskvarc/endonym/blob/main/docs/standards.md) show what `endonym` does with them, and which section decides it.

## Features

| Feature | What it adds |
|---|---|
| `registry` | `validate`, `advise`, `canonical_form` and `extlang_form`, and `OwnedRegistry` for a file that you load |
| `bundled-registry` | `BundledRegistry`, the registry inside the crate. Turns on `registry` |
| `registry-descriptions` | The names and comments in the registry, such as "Hebrew". Turns on `registry` |
| `macros` | `tag!`, `basic_range!` and `extended_range!` |
| `serde` | `Serialize` and `Deserialize` for tags, ranges and their parts |

No feature is on by default. `bundled-registry` makes a program about 0.6&nbsp;MB larger, and `registry-descriptions` adds as much again. With `serde`, a tag is checked when it is read.

## Stability

`endonym` follows [Semantic Versioning](https://semver.org). Before 1.0, a breaking change comes only in a new 0.x version, and the changelog names it.

It needs Rust 1.89.0 or later. I only raise that in a new 0.x version.

A patch release can have a newer registry. Then `validate` can accept a tag that it refused before, and a tag can get another canonical form. If you store canonical forms, keep the original tags too.

`endonym-grammar` and `endonym-macros` are internal parts of `endonym`. Any release can change them, so don't depend on them.

## Correctness

The tests have the examples from the appendix of RFC 5646 and those for filtering and lookup from RFC 4647.

- Property tests make tags, ranges and registries from the grammars in the standards.
- Fuzzing checks that `endonym`, `langtag` and `oxilangtag` accept the same tags of up to 256 bytes. It also compares filtering with a slow version that follows RFC 4647 step by step.
- A test compares the registry in the crate with the file of IANA that it was made from.
- `unsafe` is denied by default. It is allowed in two functions, for text that is known to be ASCII and for the cast from `str` to `TagKey`.
- No input makes a function panic.

## Attribution

The registry in `bundled-registry` is the [Language Subtag Registry](https://www.iana.org/assignments/language-subtag-registry/language-subtag-registry) of IANA. IANA and the IETF put their registries [under CC0 1.0](https://www.iana.org/help/licensing-terms), which lets anyone use them for any purpose.

## Community

- Ask questions in [discussions](https://github.com/mskvarc/endonym/discussions).
- Report bugs and suggest features in [issues](https://github.com/mskvarc/endonym/issues). If `endonym` disagrees with a standard, that belongs there too.
- [Contributing](https://github.com/mskvarc/endonym/blob/main/CONTRIBUTING.md) covers the setup and the checks that a pull request has to pass.
- Please report security problems privately, as the [security policy](https://github.com/mskvarc/endonym/blob/main/SECURITY.md) explains.

Everyone here follows the [Code of Conduct](https://github.com/mskvarc/endonym/blob/main/CODE_OF_CONDUCT.md).

## Licence

Licensed under either of the [Apache License, Version 2.0](https://github.com/mskvarc/endonym/blob/main/LICENSE-APACHE.md) or the [MIT licence](https://github.com/mskvarc/endonym/blob/main/LICENSE-MIT.md), at your option.

The [service for `axum`](https://github.com/mskvarc/endonym/tree/main/crates/endonym/examples/axum) is under [MIT No Attribution](https://github.com/mskvarc/endonym/blob/main/crates/endonym/examples/axum/LICENSE.md) instead, so you can copy it into your own project without a notice.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
