//! The priority lists and the available tags of the lookup and filtering benchmarks.

/// The languages of the available tags.
const LANGUAGES: [&str; 20] = [
    "en", "de", "fr", "es", "it", "pt", "nl", "sv", "da", "nb", "fi", "pl", "cs", "sk", "sl", "hr", "sr", "ru", "uk", "ja",
];

/// The regions of the available tags.
const REGIONS: [&str; 5] = ["US", "GB", "DE", "FR", "CH"];

/// The 100 available tags, pairing every language of [`LANGUAGES`] with every region of [`REGIONS`].
pub(crate) fn available_tags() -> Vec<String> {
    LANGUAGES
        .iter()
        .flat_map(|language| REGIONS.iter().map(move |region| format!("{language}-{region}")))
        .collect()
}

/// A priority list of ten ranges whose first nine find no available tag, so lookup tries every candidate of every range against all 100 tags before the last range finds `fr-CH` (RFC 4647 section 3.4 drops `x` with `private`, then `1996`).
pub(crate) const LOOKUP_PRIORITY_LIST: [&str; 10] = [
    "zh-Hant-TW",
    "zh-TW",
    "ko-KR",
    "ar-EG",
    "he-IL",
    "hi-IN",
    "th-TH",
    "vi-VN",
    "tr-TR",
    "fr-CH-1996-x-private",
];

/// A priority list of ten basic ranges, each matching some available tags under basic filtering (RFC 4647 section 3.3.1).
pub(crate) const BASIC_FILTER_PRIORITY_LIST: [&str; 10] = ["de-CH", "fr", "en-GB", "it", "es-US", "pt", "nl-DE", "sv", "da-FR", "ja"];

/// A priority list of ten extended ranges, each matching some available tags under extended filtering (RFC 4647 section 3.3.2).
pub(crate) const EXTENDED_FILTER_PRIORITY_LIST: [&str; 10] = ["de-*-CH", "*-FR", "en-*", "it-*-US", "*-GB", "pt", "nl-*", "*-*-DE", "da", "ja-*"];
