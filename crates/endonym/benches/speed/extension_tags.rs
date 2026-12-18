//! Tags with extensions and private use, the longest tags common in practice.

/// Tags with `-u-` and `-t-` extensions (the examples of RFC 6067 and RFC 6497 among them), other extensions, and private use sections.
pub(crate) const EXTENSION_TAGS: [&str; 12] = [
    "en-US-u-ca-gregory",
    "de-DE-u-co-phonebk",
    "th-TH-u-nu-thai",
    "en-u-attr-co-phonebk-ka-shifted",
    "ja-JP-u-ca-japanese-x-lvariant-JP",
    "und-Cyrl-t-und-latn-m0-ungegn",
    "ja-t-it-m0-xxx-v21a-2007",
    "hi-t-en-h0-hybrid",
    "en-a-myext-b-another",
    "zh-CN-a-myext-x-private",
    "sl-IT-rozaj-biske-1994-u-ca-gregory-x-private",
    "es-419-u-nu-latn-x-private",
];
