# Conformance

`endonym` implements BCP 47 as these standards define it. RFC 5646 defines language tags, RFC 4647 language ranges and matching, RFC 6067 the `-u-` extension with the grammar of Unicode Technical Standard #35 section 3, and RFC 6497 the `-t-` extension. The IANA Language Subtag Registry lists the subtags. Where a standard is silent or open to more than one reading, this page records the reading `endonym` takes and why.

## Conformance levels

RFC 5646 section 2.2.9 defines two classes of tag, well-formed and valid. `endonym` checks them in four steps, each stricter than the one before.

- **Well-formed.** `LanguageTag::parse`, and `parse_language_tag` of `endonym-grammar`, accept exactly the tags the ABNF of RFC 5646 section 2.1 matches, in any case.
- **Structurally sound.** `LanguageTag::check_structure` reports a repeated variant (section 2.2.5 rule 5), a repeated singleton (section 2.2.6 rule 3), and a second or third extended language subtag, positions section 2.2.2 rule 4 reserves permanently. None of the three needs a registry. A tag with such a defect is well-formed, so `parse` accepts it. `LanguageTag::uniqueness` answers the repeated-subtag part alone, and the builder and the canonical form refuse such a tag.
- **Valid.** `registry::validate` checks a tag against a registry as of its File-Date. A tag is valid when it is structurally sound and either the whole tag is grandfathered or every subtag is registered for its position (an extended language subtag as one, in the first position) or lies in a private use range.
- **Advised.** `registry::advise` lists the parts of a structurally sound tag that RFC 5646 recommends against. These are a deprecated whole tag, a tag beginning with a redundant tag that has a preferred value, a deprecated subtag, an extended language subtag in place of its primary language (sections 2.2.2 and 4.1), a variant or extended language subtag whose Prefix the tag does not match (section 3.1.8), a variant written before one it belongs after (sections 3.1.8 and 4.1), and a script that the Suppress-Script of the language, or of the extended language, names. Advice is never an error. Advice on a subtag gives its byte offset in the tag. A tag that is not structurally sound is refused before any advice, as the validity check and the canonical form refuse it.

## Parsing

`parse` accepts every well-formed tag and nothing else. The text is kept as written. Equality, ordering and hashing ignore case (section 2.1.1), and the subtag values a tag gives are in the case section 2.1.1 recommends. The 26 grandfathered tags of section 2.2.8 are compared whole and regardless of case. The nine regular ones also match the `langtag` production, and are still read as grandfathered tags, since section 2.2.8 gives each its meaning as a whole. A refused text gets the byte offset and the reason of its first defect. The reasons are an empty text or subtag, an invalid character, a subtag longer than eight characters, a subtag where the grammar expects something else (with the set of items it expects there), a fourth extended language subtag, an extension or a private use section without subtags, and a text too long.

## Length limit

RFC 5646 section 4.4.1 asks an implementation that limits the length of tags to document the limit. A tag of `endonym` is at most 65,535 bytes (`MAX_LENGTH`), since its layout records where each component ends in 16 bits. A longer text is refused with `TooLong` at byte 65,535, never truncated. A canonical form or a built tag that would pass the limit is refused the same way. Language ranges have no limit, because nothing records offsets into them.

## Language ranges and matching

- A singleton is any subtag of one letter or digit, `x` and one-character private use subtags included, as RFC 4647 section 3.3.2 defines it by shape.
- `LookupTrim::DropExtensionsAndPrivateUse`, the choice section 3.4 allows, removes everything from the first singleton after the first subtag. A range or tag that starts with a singleton (`x-whatever`, `i-klingon`) is private use or grandfathered as a whole, and keeps all of it.
- Filtering returns each tag once, for the first range of the priority list that matches it, in priority-list order and then input order.
- Lookup returns `None` where the caller's default applies, which section 3.4.1 leaves to the application. Section 3.4.1 asks for a default range to be appended to the end of the priority list.
- The crate does not map extended ranges to basic ones (section 3.2), and it has no lookup over extended ranges, which section 3.4 asks the application to define.
- Quality values belong to HTTP (RFC 9110 section 12.5.4). A priority list is an ordered sequence of ranges.

## Extensions

- For `tvalue`, revisions 74 to 79 of UTS #35 print `tvalue = alphanum{3,8} (sep alphanum{3,8})+` with `tfield = tkey tvalue`, which puts no separator after the key and so cannot match the example `m0-ungegn` of RFC 6497 itself. Revisions 55, 61, 66, 72 and 73 print `tvalue = (sep alphanum{3,8})+`, which agrees with RFC 6497 section 2.2 (`field = fsep 1*("-" 3*8alphanum)`). `endonym` follows RFC 6497.
- A `-u-` key follows UTS #35 (`alphanum alpha`), which is narrower than the two characters of RFC 6067 section 2.1, so `en-u-c1-abc` is refused.
- A repeated `-u-` key or attribute is well-formed. `keyword` returns the first keyword of a key, as RFC 6067 section 2.1 reads a repeat. `keywords` and `attributes` give every one as written and keep repeats, because attributes have no small set of values and comparing each pair would take quadratic time on a 65,535-byte tag.
- A repeated `-t-` field separator is refused (`DuplicateFieldSeparator`). RFC 6497 section 2.2 restriction c says it must not occur and, unlike RFC 6067, gives no reading for it. UTS #35 calls such an extension ill-formed.
- The `-t-` source takes no extended language subtag, since it must be canonical and the canonical form of RFC 5646 section 4.5 holds none. The irregular grandfathered tags cannot form there either. A four-letter primary language is accepted, as the RFC 5646 `language` production admits it, though UTS #35 `tlang` does not. A repeated variant in the source is accepted, as in a tag. Validity and canonical form of the source, and the date subtags of RFC 6497 section 2.5, need the registry or are semantic, and are not checked.
- A second `u` or `t` extension, which RFC 5646 section 2.2.6 makes invalid and `check_structure` reports, is not read. The first one is read, as `NormalTag::extension` finds it.
- Unicode locale identifiers that are not BCP 47 tags (with `_` separators, `root`, or a leading script) are out of scope.

## Registry

- The ABNF of RFC 5646 section 3.1.1 ends lines with `CRLF`, and the file IANA publishes uses `LF`. Both are read. A byte order mark is not part of the format and is refused at byte 0.
- A folded line, with the spaces around the fold, reads as one space, so the description of `ia` reads `Interlingua (International Auxiliary Language Association)`. Section 3.1.1 also allows a fold between two characters of a value without spaces, which would read with a space between them. Every fold of the File-Date 2026-11-30 registry falls on spaces.
- The loader leaves these unchecked:
  - the 72-byte line limit and Unicode Normalization Form C (section 3.1.1)
  - that a Subtag is written in the case its type recommends (section 3.1.4), since it is read regardless of case
  - that the Descriptions of a record differ (section 3.1.5)
  - that an extended language's Subtag equals its Preferred-Value (section 2.2.2 rule 3), so an extended language record may register a range
  - that the values of Preferred-Value, Suppress-Script (section 3.1.9), Macrolanguage (section 3.1.10) and Prefix name records the registry holds
  - that a record with a Preferred-Value is deprecated (section 3.1.7)
- The Preferred-Value of an extended language is read as a primary language subtag. Section 3.1.7 also allows an extended language range there, which no registry has used, and the loader refuses it.
- Field names, and the values of `Type` and `Scope`, are compared exactly as the registry spells them. A field the RFC does not define is ignored, as section 3.1.2 asks. An unknown `Type` or `Scope` value is refused, and so is `Scope: individual`, a value section 3.1.11 does not list.
- The loader refuses a field that section 3.1.2 keeps out of a record's type. These are `Prefix` outside extended language and variant records, `Suppress-Script`, `Macrolanguage` and `Scope` outside language and extended language records, `Tag` in a subtag record, `Subtag` in a tag record, and `File-Date` after the first record. A record must have `Type`, `Subtag` or `Tag`, at least one `Description`, and `Added`. An extended language record must also have its `Preferred-Value` and exactly one `Prefix`.
- The `File-Date` record holds that field alone (section 3.1.2). Another field RFC 5646 defines is refused there, since it belongs to a record whose `%%` line is missing.
- Ranges (`qaa..qtz`) are read in the `Subtag` field of every subtag type, with both ends of one length and in ascending order, and kept as one record. A subtag two records register, alone or in ranges, is refused, as is a tag two records register in any case, at the later of the two records. These duplicates are found once every record is read, so a record defect later in the text is reported first.
- A grandfathered record's tag must be one of the 26 grandfathered tags of the ABNF, and a redundant record's tag a normal tag (section 3.4 item 17), so neither a grandfathered nor a private use tag loads as redundant.
- Every tag a record holds, in `Tag`, `Preferred-Value` or `Prefix`, must pass the structure check (`InvalidTag`). Section 3.1.8 makes a Prefix a valid tag, and a tag that repeats a variant or holds a reserved extended language subtag is not valid. The Prefix of an extended language record must be a primary language of two or three letters and nothing else, so that the record's subtag written after it reads as that tag's one extended language subtag (section 2.2.2 rule 4 and the ABNF of section 2.1). No extended language subtag could follow anything else (`InvalidExtlangPrefix`).
- Dates are the `full-date` of RFC 3339 (four digits, two and two), and then a day of the calendar.
- `validate` treats grandfathered and private use tags as valid, and deprecated subtags too. It does not check extension and private use subtags against the registry, and it reports a structural defect before an unregistered subtag. A singleton is not checked against the Language Tag Extensions Registry either, so `en-a-foo` is valid here, while section 2.2.6 rule 2 asks for an allocated singleton and section 4.5 calls such a tag only potentially valid.
- In advice, a Prefix is matched by extended filtering (RFC 4647 section 3.3.2) against the tag cut before the subtag, which checks that the subtags of a Prefix stand before the subtag (section 3.1.8). The order of variants gets advice of its own (`VariantOrder`). A variant SHOULD follow every variant its Prefixes name, so `sl-rozaj-1994-biske` is advised `1994` after `biske`, the counterexample of section 3.1.8. A variant without a Prefix SHOULD follow those with one (section 4.1 rule 6), so `en-fonipa-scotland` is advised `fonipa` after `scotland`. Section 4.1 rule 6 also says "directly after", but the advice asks only for the order.
- Every registered extended language is advised its primary language (`ExtendedLanguage`, sections 2.2.2 and 4.1), as `zh-hak-CN` is advised `hak`, because the canonical form applies the mapping and section 3.1.7 asks for the mapping to be applied consistently. A deprecated extended language is advised as a deprecated subtag, and either advice names the primary language in use, so `ar-ajp` is advised `apc`, the Preferred-Value of the deprecated language `ajp`.
- `BeginsWithRedundantTag` names the longest redundant tag with a Preferred-Value that the tag begins with, so `zh-yue-HK` is advised `zh-yue` to `yue`, and an extended language inside that beginning gets no advice of its own. A regular grandfathered tag is not such a beginning. A whole tag that is deprecated with a Preferred-Value, such as `zh-cmn-Hans`, gets that advice alone.
- A registry refresh is a data-only patch release, which [registry-updates.md](registry-updates.md) describes. A newer registry also loads at runtime with `OwnedRegistry::from_text`, without a new release.

## Canonical form and extlang form

- The steps of RFC 5646 section 4.5 repeat until the tag settles. `sgn-DD` becomes `sgn-DE` in step 3, a redundant tag whose Preferred-Value is `gsg`, so a single pass would leave a tag that is not canonical. A registry that follows section 3.1.7 settles within two rounds of the first. A loaded registry whose preferred values replace one another in a cycle loads, and the canonical form of a tag that reaches the cycle is refused (`PreferredValueCycle`). A chain of preferred values, which section 3.1.7 forbids, is followed to its end.
- Step 2 replaces a redundant or grandfathered tag only when it is the whole tag. A longer tag that begins with one (`sgn-BR-x-foo`) keeps its spelling, and `advise` names the Preferred-Value of its beginning.
- An extended language's Preferred-Value equals the subtag (section 2.2.2 rule 3), so the registry cannot shorten the chain of an extended language whose language is deprecated. `ar-ajp` becomes `ajp` and then `apc`, in one round.
- Step 3 replaces the primary language with the extended language's Preferred-Value whatever the language is, so `en-yue` becomes `yue`, and the Prefix mismatch is left to advice (section 3.1.8).
- A variant whose replacement repeats an earlier variant is written once, where it first stands (`ja-Latn-alalc97-heploc` becomes `ja-Latn-alalc97`), so the form stays valid under section 2.2.5 rule 5. Section 4.5 does not cover this case.
- Step 1 comes before step 2. No grandfathered or redundant tag has extensions, and section 3.4 item 17 closes both sets, so looking the whole tag up as given finds the same record as looking up the ordered tag. Later rounds look up the ordered tag.
- Section 4.5 leaves the canonical form of an extension to the document that defines it. The `-u-` extension takes the form of RFC 6067 section 2.1.1, its attributes in ASCII order and its keywords in the order of their keys. The `-t-` extension takes the form of RFC 6497 section 2.3, its fields in the order of their separators. The subtags within a keyword or a field keep their order, and repeats stay. An extension that breaks its own grammar, and any other extension, keeps its subtags as written. The `-t-` source language is not made canonical, because RFC 6497 section 2.2 requires it to be canonical already and its section 2.3 defines only case and field order.
- A `-u-` keyword keeps the type `true`, and a `-t-` field the value `true`, so `en-u-kn-true` and `en-u-kn` are two canonical forms, although UTS #35 gives both one meaning. RFC 6067 section 2.1.1 and RFC 6497 section 2.3 name case and order alone, and neither removes a subtag. UTS #35 removes `true` from its canonical Unicode locale identifiers. That form is not the one of RFC 5646 section 4.5, since it also sorts the variants alphabetically and replaces aliases by CLDR data, which the crate does not carry.
- The forms are in the case of section 2.1.1, which section 4.5 lets a processor apply, and a grandfathered tag is spelled as the registry spells it. Suppress-Script is not applied, so `en-Latn-US` stays, and `advise` says the script is suppressed (section 4.1).
- A tag that is not structurally sound is refused before any step.
- In the extlang form, a Prefix of more than a primary language, which section 2.2.2 rule 2 allows ("a sequence of subtags"), cannot stand before an extended language in a well-formed tag and is refused as `Malformed`. The File-Date 2026-11-30 registry has no such Prefix. An unregistered extended language that the Prefix pushes into the second position is refused as `ReservedExtlang` (`hak-abc`).

## Building tags

- `TagParts` takes one extended language subtag, so the reserved positions cannot be built. It writes the parts in the case of section 2.1.1, with the extensions in the order of their singletons. It refuses, in this order, an extension without subtags, a text the grammar refuses (one longer than 65,535 bytes, or an extended language after a primary language of four or more letters), and a tag that is not structurally sound.
- Parts that spell one of the nine regular grandfathered tags, such as `zh` with the variant `guoyu`, make that grandfathered tag, as parsing the text does (section 2.2.8).

## Macros

- `tag!`, `basic_range!` and `extended_range!` take one string literal, raw or with escapes, which are resolved before the check. A byte string, several literals and any other expression are refused with a message that asks for one string literal, and a literal with a suffix with a message that names the suffix.
- `tag!` accepts exactly what `parse` accepts, structural defects included, so `tag!("de-1996-1996")` builds a tag whose `uniqueness` is `Duplicated`.
- A refusal fails the build with the parser's own message after a lead, on the literal, such as "not a well-formed language tag: invalid character '_' at byte 2".
