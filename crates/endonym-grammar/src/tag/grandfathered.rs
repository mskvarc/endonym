//! The grandfathered tags of RFC 5646 section 2.2.8.

use core::{
    fmt::{self, Display, Formatter},
    ops::RangeInclusive,
};

/// One of the 26 grandfathered tags, which were registered under RFC 3066 and which RFC 5646 section 2.2.8 keeps as whole units.
///
/// `Display` and [`Grandfathered::as_str`] give the spelling of the IANA Language Subtag Registry.
///
/// Exhaustive, because RFC 5646 section 2.2.8 closes the list and no tag will join it.
///
/// ```
/// # use endonym_grammar::tag::{Grandfathered, GrandfatheredClass};
/// assert_eq!(Grandfathered::IKlingon.as_str(), "i-klingon");
/// assert_eq!(
///     Grandfathered::IKlingon.class(),
///     GrandfatheredClass::Irregular
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Grandfathered {
    /// `art-lojban`, regular.
    ArtLojban,
    /// `cel-gaulish`, regular.
    CelGaulish,
    /// `en-GB-oed`, irregular.
    EnGbOed,
    /// `i-ami`, irregular.
    IAmi,
    /// `i-bnn`, irregular.
    IBnn,
    /// `i-default`, irregular.
    IDefault,
    /// `i-enochian`, irregular.
    IEnochian,
    /// `i-hak`, irregular.
    IHak,
    /// `i-klingon`, irregular.
    IKlingon,
    /// `i-lux`, irregular.
    ILux,
    /// `i-mingo`, irregular.
    IMingo,
    /// `i-navajo`, irregular.
    INavajo,
    /// `i-pwn`, irregular.
    IPwn,
    /// `i-tao`, irregular.
    ITao,
    /// `i-tay`, irregular.
    ITay,
    /// `i-tsu`, irregular.
    ITsu,
    /// `no-bok`, regular.
    NoBok,
    /// `no-nyn`, regular.
    NoNyn,
    /// `sgn-BE-FR`, irregular.
    SgnBeFr,
    /// `sgn-BE-NL`, irregular.
    SgnBeNl,
    /// `sgn-CH-DE`, irregular.
    SgnChDe,
    /// `zh-guoyu`, regular.
    ZhGuoyu,
    /// `zh-hakka`, regular.
    ZhHakka,
    /// `zh-min`, regular.
    ZhMin,
    /// `zh-min-nan`, regular.
    ZhMinNan,
    /// `zh-xiang`, regular.
    ZhXiang,
}

/// The two classes of grandfathered tag in RFC 5646 section 2.2.8.
///
/// Exhaustive, because the section defines exactly these two.
///
/// ```
/// # use endonym_grammar::tag::{Grandfathered, GrandfatheredClass};
/// assert_eq!(Grandfathered::ZhHakka.class(), GrandfatheredClass::Regular);
/// assert_eq!(Grandfathered::IHak.class(), GrandfatheredClass::Irregular);
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum GrandfatheredClass {
    /// Matches the `langtag` production, but its subtags carry the meaning of the whole registration rather than their own.
    Regular,
    /// Does not match the `langtag` production; well-formed only as a grandfathered tag.
    Irregular,
}

impl Grandfathered {
    /// The 26 grandfathered tags, in the order of their spellings.
    pub const ALL: [Grandfathered; 26] = [
        Grandfathered::ArtLojban,
        Grandfathered::CelGaulish,
        Grandfathered::EnGbOed,
        Grandfathered::IAmi,
        Grandfathered::IBnn,
        Grandfathered::IDefault,
        Grandfathered::IEnochian,
        Grandfathered::IHak,
        Grandfathered::IKlingon,
        Grandfathered::ILux,
        Grandfathered::IMingo,
        Grandfathered::INavajo,
        Grandfathered::IPwn,
        Grandfathered::ITao,
        Grandfathered::ITay,
        Grandfathered::ITsu,
        Grandfathered::NoBok,
        Grandfathered::NoNyn,
        Grandfathered::SgnBeFr,
        Grandfathered::SgnBeNl,
        Grandfathered::SgnChDe,
        Grandfathered::ZhGuoyu,
        Grandfathered::ZhHakka,
        Grandfathered::ZhMin,
        Grandfathered::ZhMinNan,
        Grandfathered::ZhXiang,
    ];

    /// The tag as the registry spells it, such as `en-GB-oed`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Grandfathered::ArtLojban => "art-lojban",
            Grandfathered::CelGaulish => "cel-gaulish",
            Grandfathered::EnGbOed => "en-GB-oed",
            Grandfathered::IAmi => "i-ami",
            Grandfathered::IBnn => "i-bnn",
            Grandfathered::IDefault => "i-default",
            Grandfathered::IEnochian => "i-enochian",
            Grandfathered::IHak => "i-hak",
            Grandfathered::IKlingon => "i-klingon",
            Grandfathered::ILux => "i-lux",
            Grandfathered::IMingo => "i-mingo",
            Grandfathered::INavajo => "i-navajo",
            Grandfathered::IPwn => "i-pwn",
            Grandfathered::ITao => "i-tao",
            Grandfathered::ITay => "i-tay",
            Grandfathered::ITsu => "i-tsu",
            Grandfathered::NoBok => "no-bok",
            Grandfathered::NoNyn => "no-nyn",
            Grandfathered::SgnBeFr => "sgn-BE-FR",
            Grandfathered::SgnBeNl => "sgn-BE-NL",
            Grandfathered::SgnChDe => "sgn-CH-DE",
            Grandfathered::ZhGuoyu => "zh-guoyu",
            Grandfathered::ZhHakka => "zh-hakka",
            Grandfathered::ZhMin => "zh-min",
            Grandfathered::ZhMinNan => "zh-min-nan",
            Grandfathered::ZhXiang => "zh-xiang",
        }
    }

    /// Whether the tag also matches the `langtag` production.
    #[must_use]
    pub const fn class(self) -> GrandfatheredClass {
        match self {
            Grandfathered::ArtLojban
            | Grandfathered::CelGaulish
            | Grandfathered::NoBok
            | Grandfathered::NoNyn
            | Grandfathered::ZhGuoyu
            | Grandfathered::ZhHakka
            | Grandfathered::ZhMin
            | Grandfathered::ZhMinNan
            | Grandfathered::ZhXiang => GrandfatheredClass::Regular,
            Grandfathered::EnGbOed
            | Grandfathered::IAmi
            | Grandfathered::IBnn
            | Grandfathered::IDefault
            | Grandfathered::IEnochian
            | Grandfathered::IHak
            | Grandfathered::IKlingon
            | Grandfathered::ILux
            | Grandfathered::IMingo
            | Grandfathered::INavajo
            | Grandfathered::IPwn
            | Grandfathered::ITao
            | Grandfathered::ITay
            | Grandfathered::ITsu
            | Grandfathered::SgnBeFr
            | Grandfathered::SgnBeNl
            | Grandfathered::SgnChDe => GrandfatheredClass::Irregular,
        }
    }

    /// The grandfathered tag that `text` spells in any case, if there is one.
    ///
    /// Most tags are shorter or longer than every spelling, or start with a letter no spelling starts with, and are answered without a comparison; the rest are compared with the spellings that share their first letter.
    #[inline]
    pub(crate) fn find(text: &str) -> Option<Grandfathered> {
        if SPELLING_LENGTHS.contains(&text.len()) {
            Grandfathered::spelled(text)
        } else {
            None
        }
    }

    /// [`Grandfathered::find`] for a text as long as some spelling.
    fn spelled(text: &str) -> Option<Grandfathered> {
        Grandfathered::sharing_first_letter(*text.as_bytes().first()?)
            .iter()
            .copied()
            .find(|tag| tag.as_str().eq_ignore_ascii_case(text))
    }

    /// The tags whose spelling starts with `first`, in either case.
    const fn sharing_first_letter(first: u8) -> &'static [Grandfathered] {
        match first.to_ascii_lowercase() {
            b'a' => &[Grandfathered::ArtLojban],
            b'c' => &[Grandfathered::CelGaulish],
            b'e' => &[Grandfathered::EnGbOed],
            b'i' => &[
                Grandfathered::IAmi,
                Grandfathered::IBnn,
                Grandfathered::IDefault,
                Grandfathered::IEnochian,
                Grandfathered::IHak,
                Grandfathered::IKlingon,
                Grandfathered::ILux,
                Grandfathered::IMingo,
                Grandfathered::INavajo,
                Grandfathered::IPwn,
                Grandfathered::ITao,
                Grandfathered::ITay,
                Grandfathered::ITsu,
            ],
            b'n' => &[Grandfathered::NoBok, Grandfathered::NoNyn],
            b's' => &[Grandfathered::SgnBeFr, Grandfathered::SgnBeNl, Grandfathered::SgnChDe],
            b'z' => &[
                Grandfathered::ZhGuoyu,
                Grandfathered::ZhHakka,
                Grandfathered::ZhMin,
                Grandfathered::ZhMinNan,
                Grandfathered::ZhXiang,
            ],
            _no_spelling_starts_with_it => &[],
        }
    }
}

impl Display for Grandfathered {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.pad(self.as_str())
    }
}

/// The lengths of the 26 spellings, from `i-ami` to `cel-gaulish`.
const SPELLING_LENGTHS: RangeInclusive<usize> = 5..=11;

#[cfg(test)]
mod tests {
    extern crate std;

    use crate::tag::{Grandfathered, GrandfatheredClass, grandfathered::SPELLING_LENGTHS};

    #[test]
    fn the_spelling_lengths_run_from_the_shortest_spelling_to_the_longest() {
        let lengths = Grandfathered::ALL.iter().map(|tag| tag.as_str().len());
        assert_eq!(lengths.clone().min(), Some(*SPELLING_LENGTHS.start()));
        assert_eq!(lengths.max(), Some(*SPELLING_LENGTHS.end()));
    }

    #[test]
    fn every_spelling_finds_its_own_tag_in_any_case() {
        for tag in Grandfathered::ALL {
            assert_eq!(Grandfathered::find(tag.as_str()), Some(tag));
            assert_eq!(Grandfathered::find(&tag.as_str().to_ascii_uppercase()), Some(tag));
            assert_eq!(Grandfathered::find(&tag.as_str().to_ascii_lowercase()), Some(tag));
        }
    }

    #[test]
    fn each_tag_is_among_the_tags_sharing_its_first_letter_and_only_there() {
        for tag in Grandfathered::ALL {
            let first = tag.as_str().as_bytes()[0];
            for letter in b'a'..=b'z' {
                let listed = Grandfathered::sharing_first_letter(letter).contains(&tag);
                assert_eq!(listed, letter == first.to_ascii_lowercase(), "{tag} under {}", char::from(letter));
                assert_eq!(Grandfathered::sharing_first_letter(letter.to_ascii_uppercase()).contains(&tag), listed);
            }
        }
    }

    #[test]
    fn every_tag_is_listed_once_in_the_order_of_its_spelling() {
        assert!(Grandfathered::ALL.is_sorted());
        assert!(
            Grandfathered::ALL
                .windows(2)
                .all(|pair| pair[0].as_str().to_ascii_lowercase() < pair[1].as_str().to_ascii_lowercase())
        );
    }

    #[test]
    fn nine_tags_are_regular_and_seventeen_irregular() {
        let regular = Grandfathered::ALL.iter().filter(|tag| tag.class() == GrandfatheredClass::Regular).count();
        assert_eq!((regular, Grandfathered::ALL.len() - regular), (9, 17));
    }

    #[test]
    fn a_tag_displays_as_its_spelling_and_takes_a_width() {
        for tag in Grandfathered::ALL {
            assert_eq!(std::format!("{tag}"), tag.as_str());
        }
        assert_eq!(std::format!("{:>8}|{:<8}|", Grandfathered::IAmi, Grandfathered::IBnn), "   i-ami|i-bnn   |");
    }

    #[test]
    fn a_prefix_or_extension_of_a_spelling_finds_nothing() {
        assert_eq!(Grandfathered::find("i-klingo"), None);
        assert_eq!(Grandfathered::find("i-klingon-x"), None);
        assert_eq!(Grandfathered::find("i-foo"), None);
    }
}
