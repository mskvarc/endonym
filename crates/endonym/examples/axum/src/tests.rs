//! The service, asked without a socket.

use crate::app;
use axum::{
    body::{self, Body},
    http::{
        Request,
        header::{ACCEPT_LANGUAGE, CONTENT_LANGUAGE, VARY},
    },
};
use tower::ServiceExt;

/// Asks for a greeting with these `Accept-Language` headers, and gives its language and its text.
async fn greeting(headers: &[&str]) -> (String, String) {
    let mut request = Request::get("/");
    for header in headers {
        request = request.header(ACCEPT_LANGUAGE, *header);
    }
    let response = app().oneshot(request.body(Body::empty()).unwrap()).await.unwrap();
    assert_eq!(response.headers()[VARY], "accept-language");
    let language = response.headers()[CONTENT_LANGUAGE].to_str().unwrap().to_owned();
    let text = body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (language, String::from_utf8(text.to_vec()).unwrap())
}

/// The language of the greeting for a request with one `Accept-Language` header.
async fn language(header: &str) -> String {
    greeting(&[header]).await.0
}

#[tokio::test]
async fn the_highest_weight_wins_wherever_it_stands() {
    assert_eq!(language("fr;q=0.5, de").await, "de");
    assert_eq!(language("fr;q=0.05, de;q=0.5").await, "de");
    assert_eq!(language("fr;q=1.000, de;q=0.999").await, "fr");
}

#[tokio::test]
async fn equal_weights_keep_the_order_of_the_header() {
    assert_eq!(language("fr, de").await, "fr");
    assert_eq!(language("de;q=0.8, fr;q=0.8").await, "de");
}

#[tokio::test]
async fn a_region_that_is_missing_falls_back_to_the_language() {
    assert_eq!(language("de-AT").await, "de");
    assert_eq!(language("DE-ch-1996").await, "de-CH");
    assert_eq!(language("fr-CA-u-ca-gregory, de").await, "fr");
}

#[tokio::test]
async fn a_reader_without_a_known_language_gets_english() {
    assert_eq!(greeting(&[]).await, ("en".to_owned(), "Hello".to_owned()));
    assert_eq!(language("sl").await, "en");
    assert_eq!(language("*").await, "en");
    assert_eq!(language("de;q=0").await, "en");
}

#[tokio::test]
async fn what_is_not_a_range_is_left_out() {
    assert_eq!(language("en_GB, fr;q=2, de;q=0.1234, de;level=1, , de-CH ; Q=0.1").await, "de-CH");
}

#[tokio::test]
async fn several_headers_are_one_list() {
    assert_eq!(greeting(&["fr;q=0.5", "de-CH"]).await, ("de-CH".to_owned(), "Grüezi".to_owned()));
}

#[tokio::test]
async fn a_long_list_is_cut() {
    let long = format!("{}de", "sl,".repeat(32));
    assert_eq!(language(&long).await, "en");
}
