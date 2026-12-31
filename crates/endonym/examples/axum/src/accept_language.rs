//! The `Accept-Language` header of a request (RFC 9110 section 12.5.4).

use axum::{
    extract::FromRequestParts,
    http::{HeaderMap, header::ACCEPT_LANGUAGE, request::Parts},
};
use endonym::range::BasicRange;
use std::{cmp::Reverse, convert::Infallible, future};

/// The most languages that are read from a request. Every one of them is compared with every translation, and a client can send as many as it likes.
const MOST_RANGES: usize = 32;

/// The languages that the reader understands, the best one first.
///
/// A part of the header that isn't a language range is left out, because a greeting in another language is better than an error. Without the header, the list is empty.
pub(crate) struct AcceptLanguage(pub(crate) Vec<BasicRange>);

impl<S: Sync> FromRequestParts<S> for AcceptLanguage {
    type Rejection = Infallible;

    fn from_request_parts(parts: &mut Parts, _: &S) -> impl Future<Output = Result<AcceptLanguage, Infallible>> {
        future::ready(Ok(AcceptLanguage(ranges(&parts.headers))))
    }
}

/// How much the reader wants a language, in thousandths, from 0 to 1000. A weight has at most three digits after the point (RFC 9110 section 12.4.2).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Weight(u16);

impl Weight {
    /// The weight of a language that the reader doesn't want.
    const NONE: Weight = Weight(0);
    /// The weight of a language without a `q`.
    const FULL: Weight = Weight(1000);

    /// The weight that `text` spells, such as `0.8`, or `None` if it isn't one.
    fn parse(text: &str) -> Option<Weight> {
        let (whole, digits) = text.split_once('.').unwrap_or((text, ""));
        if digits.len() > 3 || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        let thousandths = format!("{digits:0<3}").parse().ok()?;
        match (whole, thousandths) {
            ("0", thousandths) => Some(Weight(thousandths)),
            ("1", 0) => Some(Weight::FULL),
            _ => None,
        }
    }
}

/// The ranges in the header, those with the highest weight first. Ranges with the same weight stay in the order of the header.
fn ranges(headers: &HeaderMap) -> Vec<BasicRange> {
    let mut weighted: Vec<(Weight, BasicRange)> = headers
        .get_all(ACCEPT_LANGUAGE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .take(MOST_RANGES)
        .filter_map(weighted_range)
        .filter(|(weight, _)| *weight > Weight::NONE)
        .collect();
    weighted.sort_by_key(|(weight, _)| Reverse(*weight));
    weighted.into_iter().map(|(_, range)| range).collect()
}

/// One element of the header, such as `de;q=0.8`.
fn weighted_range(element: &str) -> Option<(Weight, BasicRange)> {
    let (range, weight) = match element.split_once(';') {
        Some((range, parameter)) => {
            let (name, value) = parameter.trim().split_once('=')?;
            (range, name.eq_ignore_ascii_case("q").then(|| Weight::parse(value))??)
        }
        None => (element, Weight::FULL),
    };
    Some((weight, range.trim().parse().ok()?))
}
