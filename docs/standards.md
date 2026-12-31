# How `endonym` follows its standards

This page shows what `endonym` does with unusual tags, and which section of a standard decides it. It is for people who need the same result as another program, or who wonder why a tag was refused. The [overview](../README.md#standards) lists the standards.

**Rules** · [Syntax](#syntax) · [Validity](#validity) · [Canonical form](#canonical-form) · [Ranges and matching](#ranges-and-matching) · [The extensions `u` and `t`](#the-extensions-u-and-t) · [Building](#building) · [The registry file](#the-registry-file)\
**Compare** · [Where other parsers differ](#where-other-parsers-differ)

## Syntax

`parse` accepts every tag that is well-formed by [RFC 5646](https://www.rfc-editor.org/rfc/rfc5646) and nothing else. It only looks at the form. To find out whether the subtags exist, call [`validate`](#validity).

| Input | Result |
|---|---|
| `en_GB` | Refused, because a tag only has letters, digits and hyphens ([§&nbsp;2.1](https://www.rfc-editor.org/rfc/rfc5646#section-2.1)) |
| `EN-latn-gb` | Accepted and kept as written. It equals `en-Latn-GB`, because the case has no meaning ([§&nbsp;2.1.1](https://www.rfc-editor.org/rfc/rfc5646#section-2.1.1)) |
| `zh-CN-Hans` | Refused, because a script comes before a region ([§&nbsp;2.2.4](https://www.rfc-editor.org/rfc/rfc5646#section-2.2.4)) |
| `a-de` | Refused, because a tag can't start with an extension ([§&nbsp;2.2.6](https://www.rfc-editor.org/rfc/rfc5646#section-2.2.6)) |
| `tlh-a-b-foo` | Refused, because the extension `a` is empty ([§&nbsp;2.2.6](https://www.rfc-editor.org/rfc/rfc5646#section-2.2.6)) |
| `root` | Accepted, because the form allows a language with four letters ([§&nbsp;2.2.1](https://www.rfc-editor.org/rfc/rfc5646#section-2.2.1)) |
| `x-shop` | Accepted. It has no language, because all of it is private ([§&nbsp;2.2.7](https://www.rfc-editor.org/rfc/rfc5646#section-2.2.7)) |
| `i-klingon`, `zh-min-nan` | Accepted as grandfathered tags, see below ([§&nbsp;2.2.8](https://www.rfc-editor.org/rfc/rfc5646#section-2.2.8)) |
| `de-1996-1996` | Accepted, but not valid, because a variant can't be repeated ([§&nbsp;2.2.5](https://www.rfc-editor.org/rfc/rfc5646#section-2.2.5)) |
| `en-a-bbb-a-ccc` | Accepted, but not valid, because an extension can't be repeated ([§&nbsp;2.2.6](https://www.rfc-editor.org/rfc/rfc5646#section-2.2.6)) |
| `zh-cmn-yue` | Accepted, but not valid, because only one extended language is allowed ([§&nbsp;2.2.2](https://www.rfc-editor.org/rfc/rfc5646#section-2.2.2)) |

- For the last three, `parse` follows the definition of a well-formed tag in [§&nbsp;2.2.9](https://www.rfc-editor.org/rfc/rfc5646#section-2.2.9), which only asks that a tag matches the grammar. `check_structure` finds these mistakes without a registry. `validate`, `canonical_form` and `TagParts` refuse them too.
- Grandfathered tags are 26 old tags that mean something only as a whole. `language()` and `region()` return `None` for them. Nine of them, such as `zh-min-nan`, look like other tags, and `endonym` still treats them as a whole.
- A tag can have up to 65,535 bytes. A longer one is an error and is never cut. The standard allows a limit and asks for it to be documented ([§&nbsp;4.4.1](https://www.rfc-editor.org/rfc/rfc5646#section-4.4.1)).

## Validity

A tag is valid if the [IANA registry](https://www.iana.org/assignments/language-subtag-registry/language-subtag-registry) has its languages, script, region and variants, and if no variant or extension is repeated ([§&nbsp;2.2.9](https://www.rfc-editor.org/rfc/rfc5646#section-2.2.9)). `validate` checks that. `advise` lists what the standard recommends against in a valid tag, and none of it is an error.

| Tag | Result |
|---|---|
| `en-UK` | Not valid, because the region code is `GB` |
| `qaa-QM` | Valid, because the registry has ranges for private use ([§&nbsp;2.2.1](https://www.rfc-editor.org/rfc/rfc5646#section-2.2.1), [§&nbsp;2.2.4](https://www.rfc-editor.org/rfc/rfc5646#section-2.2.4)) |
| `x-shop`, `i-klingon` | Valid, because private and grandfathered tags always are ([§&nbsp;2.2.9](https://www.rfc-editor.org/rfc/rfc5646#section-2.2.9)) |
| `iw-IL` | Valid. `advise` says that `he` replaces `iw` ([§&nbsp;3.1.6](https://www.rfc-editor.org/rfc/rfc5646#section-3.1.6)) |
| `en-1996` | Valid. `advise` says that `1996` belongs to German ([§&nbsp;3.1.8](https://www.rfc-editor.org/rfc/rfc5646#section-3.1.8)) |
| `en-Latn` | Valid. `advise` says that English doesn't need `Latn` ([§&nbsp;3.1.9](https://www.rfc-editor.org/rfc/rfc5646#section-3.1.9)) |
| `zh-yue-HK` | Valid. `advise` recommends `yue` in place of `zh-yue` ([§&nbsp;2.2.2](https://www.rfc-editor.org/rfc/rfc5646#section-2.2.2)) |
| `sl-rozaj-1994-biske` | Valid. `advise` says that `1994` comes after `biske` ([§&nbsp;3.1.8](https://www.rfc-editor.org/rfc/rfc5646#section-3.1.8)) |
| `en-a-foo` | Valid, although nobody has registered the extension `a`, see below |

- `validate` follows the definition in [§&nbsp;2.2.9](https://www.rfc-editor.org/rfc/rfc5646#section-2.2.9), which doesn't mention the letter of an extension. [§&nbsp;2.2.6](https://www.rfc-editor.org/rfc/rfc5646#section-2.2.6) says that this letter has to be registered, and so far only `t` and `u` are. `endonym` doesn't check that. It doesn't check the subtags of an extension either, and the same section leaves that open.
- The result depends on the date of the registry. The one in the crate has a date, `file_date()`, and `OwnedRegistry::from_text` loads a newer one.

## Canonical form

`canonical_form` follows the steps in [§&nbsp;4.5](https://www.rfc-editor.org/rfc/rfc5646#section-4.5). It also writes the usual case of each subtag, which the standard leaves open.

| Tag | Canonical form |
|---|---|
| `iw-IL` | `he-IL`, because `iw` has a replacement |
| `zh-cmn-Hans` | `cmn-Hans`, because the registry replaces this tag as a whole |
| `zh-yue-HK` | `yue-HK`, because an extended language replaces the language before it |
| `en-b-ccc-a-aaa` | `en-a-aaa-b-ccc`, because extensions are in alphabetical order |
| `en-latn-us` | `en-Latn-US`. A script that isn't needed stays |
| `hy-arevela` | Stays, because `arevela` is deprecated without a replacement |
| `sl-rozaj-1994-biske` | Stays. Putting variants in order is allowed here but not required |
| `sgn-DD` | `gsg`, see below |
| `sgn-BR-x-foo` | Stays, see below |
| `ja-Latn-alalc97-heploc` | `ja-Latn-alalc97`, see below |
| `en-u-kn-true` | Stays, see below |

- The steps run until nothing changes. `sgn-DD` first becomes `sgn-DE`, and the registry replaces that with `gsg`. After a single run, the result wouldn't be canonical.
- The registry replaces `sgn-BR` with `bzs`, but only as a whole tag. A longer tag that starts with it keeps it, and `advise` names the replacement.
- `heploc` is replaced by `alalc97`. If the tag already has `alalc97`, it is written only once, because a tag with a repeated variant isn't valid. The standard doesn't mention this case.
- In the extension `u`, the attributes and keys are put in alphabetical order ([§&nbsp;2.1.1](https://www.rfc-editor.org/rfc/rfc6067#section-2.1.1)). In `t`, the fields are ([§&nbsp;2.3](https://www.rfc-editor.org/rfc/rfc6497#section-2.3)). Neither RFC removes a subtag, so `true` stays. [UTS&nbsp;35](https://www.unicode.org/reports/tr35/#Canonical_Unicode_Locale_Identifiers) has another canonical form, which removes it.
- An extension that breaks its own rules keeps its subtags in the order in which they were written.
- `extlang_form` returns the other form of section 4.5, such as `zh-hak-CN` for `hak-CN`.
- If a registry that you loaded has replacements that go round in a circle, the result is an error.

## Ranges and matching

[RFC 4647](https://www.rfc-editor.org/rfc/rfc4647) has two kinds of ranges. `BasicRange` is for `filter_basic` and `lookup`, and `ExtendedRange` is for `filter_extended`.

| Input | Result |
|---|---|
| `de-*-CH` as a `BasicRange` | Refused, because `*` has to stand alone there ([§&nbsp;2.1](https://www.rfc-editor.org/rfc/rfc4647#section-2.1)) |
| `de-a` as a range | Accepted, although it isn't a tag ([§&nbsp;2.1](https://www.rfc-editor.org/rfc/rfc4647#section-2.1)) |
| Basic filtering of `de-Latn-DE` with `de-DE` | No match, because the tag doesn't start with the range ([§&nbsp;3.3.1](https://www.rfc-editor.org/rfc/rfc4647#section-3.3.1)) |
| Extended filtering of the same | A match, because `Latn` can stand in between ([§&nbsp;3.3.2](https://www.rfc-editor.org/rfc/rfc4647#section-3.3.2)) |
| Extended filtering of `de-x-DE` with `de-*-DE` | No match, because everything after the `x` is private ([§&nbsp;3.3.2](https://www.rfc-editor.org/rfc/rfc4647#section-3.3.2)) |
| Lookup of `de-CH` in `de`, `de-CH-1996` | `de`, because lookup only makes the range shorter ([§&nbsp;3.4](https://www.rfc-editor.org/rfc/rfc4647#section-3.4)) |
| Lookup of `en` in `en-GB` | `None`, for the same reason ([§&nbsp;3.4](https://www.rfc-editor.org/rfc/rfc4647#section-3.4)) |
| Lookup of `*` | `None`, because `*` is skipped ([§&nbsp;3.4](https://www.rfc-editor.org/rfc/rfc4647#section-3.4)) |

- When nothing fits, `lookup` returns `None`, and you pick the default ([§&nbsp;3.4.1](https://www.rfc-editor.org/rfc/rfc4647#section-3.4.1)).
- Filtering returns each tag once, even if several ranges match it. The tags come in the order of the ranges.
- `LookupTrim::DropExtensionsAndPrivateUse` ignores extensions and private subtags on both sides, which the standard allows ([§&nbsp;3.4](https://www.rfc-editor.org/rfc/rfc4647#section-3.4)). A tag that is private or grandfathered as a whole keeps everything.
- There is no lookup with an `ExtendedRange`. The standard leaves its result to each application ([§&nbsp;3.4](https://www.rfc-editor.org/rfc/rfc4647#section-3.4)).
- The weights in `Accept-Language`, such as `q=0.8`, are a part of HTTP. Sort the ranges by them first, as the [service for `axum`](../crates/endonym/examples/axum/src/accept_language.rs) does.

## The extensions `u` and `t`

`unicode_extension` reads the extension `u` of [RFC 6067](https://www.rfc-editor.org/rfc/rfc6067), and `transformed_extension` reads the `t` of [RFC 6497](https://www.rfc-editor.org/rfc/rfc6497). Both have more rules than a tag, so they can return an error for a tag that `parse` accepts.

| Tag | Result |
|---|---|
| `en-u-ca-gregory-ca-buddhist` | `keyword` returns `gregory`, because only the first one counts ([§&nbsp;2.1](https://www.rfc-editor.org/rfc/rfc6067#section-2.1)) |
| `en-u-kn` | A key without a value, which stands for `true` ([UTS&nbsp;35](https://www.unicode.org/reports/tr35/#Key_And_Type_Definitions)) |
| `en-u-c1-abc` | Refused, because a key ends with a letter ([UTS&nbsp;35](https://www.unicode.org/reports/tr35/#ukey)) |
| `en-t-m0-abc-m0-def` | Refused, because a field can't be repeated ([§&nbsp;2.2](https://www.rfc-editor.org/rfc/rfc6497#section-2.2)) |
| `en-t-zh-yue` | Refused, because the source has to be canonical, and a canonical tag has no extended language ([§&nbsp;2.2](https://www.rfc-editor.org/rfc/rfc6497#section-2.2)) |
| `en-u-ca-roc-u-ca-buddhist` | The first extension is read. The tag isn't valid ([§&nbsp;2.2.6](https://www.rfc-editor.org/rfc/rfc5646#section-2.2.6)) |

- RFC 6067 allows any two characters for a key, and leaves the definition to UTS&nbsp;35. That one is narrower, and `endonym` follows it.
- The grammar for `t` in [UTS&nbsp;35](https://www.unicode.org/reports/tr35/#tvalue) would refuse `en-t-m0-ungegn`, although a value like this is in the examples of RFC 6497. `endonym` follows the RFC and accepts it.
- `keywords` also returns the repeated keys, in the order of the tag.
- `endonym` doesn't look up whether the source of `t` is canonical in other ways, so it accepts `en-t-iw`.
- `endonym` doesn't know which keys and values exist. That is in the data of CLDR.
- Identifiers of UTS&nbsp;35 that aren't language tags, such as `en_US`, are refused.

## Building

- `TagParts` writes the usual case of each subtag and puts extensions in alphabetical order. It returns an error if an extension is empty, a part is repeated, or the parts don't make a well-formed tag. It doesn't look in the registry.
- `zh` with the variant `guoyu` is the grandfathered tag `zh-guoyu`, as if you had parsed it.
- `tag!` accepts what `parse` accepts, so `tag!("de-1996-1996")` compiles.

## The registry file

`OwnedRegistry::from_text` reads the file as [§&nbsp;3.1.1](https://www.rfc-editor.org/rfc/rfc5646#section-3.1.1) describes it. The error says at which byte the mistake is.

| Input | Result |
|---|---|
| Lines that end with LF or CRLF | Both are read. The standard asks for CRLF, and the file of IANA has LF |
| A byte order mark | Refused |
| A field with an unknown name | Ignored ([§&nbsp;3.1.2](https://www.rfc-editor.org/rfc/rfc5646#section-3.1.2)) |
| A record with an unknown `Type` | Refused |
| A subtag in two records of the same type | Refused |
| The date `2005-02-30` | Refused, because there is no such day |

- `endonym` doesn't check everything that the standard asks of the file. The length of the lines, the Unicode normal form and the case of the subtags don't matter. It also doesn't check that a replacement is in the registry itself.
- A long value can be split over several lines. The parts are joined with one space.

## Where other parsers differ

The Rust crates are [`langtag`](https://crates.io/crates/langtag) 1.1.0, [`oxilangtag`](https://crates.io/crates/oxilangtag) 0.1.6, [`language-tags`](https://crates.io/crates/language-tags) 0.3.2 and [`icu_locale`](https://crates.io/crates/icu_locale) 2.4.1. The others are `Locale.Builder` in Java 26, `Intl.getCanonicalLocales` in Node.js 26.15.1 and `x/text/language` 0.45.0 for Go.

`icu_locale` and Node.js follow UTS&nbsp;35, which refuses some tags that RFC 5646 allows.

| Input | Results |
|---|---|
| `en_US` | Go reads `en-US`. All others refuse it |
| `x-abcdefghi` | `language-tags` accepts it, although a subtag has at most eight characters. All others refuse it |
| `x-whatever` | `icu_locale` and Node.js refuse it. All others accept it |
| `i-klingon`, `zh-cmn-Hans` | `icu_locale` and Node.js refuse them. All others accept them |
| `de-1996-1996` | `icu_locale` and Node.js refuse it. Go drops the repeated variant. The others accept it, and `validate` of `language-tags` and `endonym` reports it |
| `zh-min-nan` | A grandfathered tag for `endonym`. `langtag` treats it as a normal tag with the language `zh`. Java and Go change it to `nan`. `icu_locale` and Node.js refuse it |
| `abcd` | `icu_locale`, Node.js and Go refuse it. All others accept it |
| `EN-latn-gb` | `endonym` and `langtag` keep the case, and so does `parse` of `oxilangtag`. The others change it to `en-Latn-GB` |

The next table has the canonical form for those that make one. Java and Go do it while they parse. `langtag` and `oxilangtag` don't make one.

| Input | Results |
|---|---|
| `iw-IL` | All write `he-IL` |
| `en-BU` | Java keeps it, and all others write `en-MM` |
| `zh-cmn-Hans` | `endonym`, `language-tags`, Java and Go write `cmn-Hans` |
| `sgn-DD` | `endonym`, `icu_locale` and Node.js write `gsg`. `language-tags` and Go write `sgn-DE`, and Java keeps the tag |
| `sgn-BR-x-foo` | `icu_locale` and Node.js write `bzs-x-foo`. All others keep the tag |
| `en-Latn` | `language-tags` removes the script and writes `en`. All others keep it |
| `en-u-kn-true` | `icu_locale` and Node.js write `en-u-kn`. All others keep the tag |
| `mo` | Go writes `ro-MD`, Java keeps it, and all others write `ro` |
