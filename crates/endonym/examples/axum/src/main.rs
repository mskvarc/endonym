//! An axum service that answers in the language of the reader.
//!
//! A browser sends the languages of its user in the `Accept-Language` header, such as `de-CH, de;q=0.8, en;q=0.5`. The service puts them in order and looks up the best translation that it has.
//!
//! Start it in this folder, then ask for a greeting as two different readers.
//!
//! ```sh
//! cargo run
//! curl -i http://127.0.0.1:3000/ -H 'Accept-Language: fr;q=0.5, de-AT'
//! curl -i http://127.0.0.1:3000/ -H 'Accept-Language: sl'
//! ```

mod accept_language;
#[cfg(test)]
mod tests;

use crate::accept_language::AcceptLanguage;
use axum::{
    Router,
    http::header::{CONTENT_LANGUAGE, VARY},
    response::IntoResponse,
    routing::get,
};
use endonym::{
    range::{LookupTrim, lookup},
    tag,
    tag::LanguageTag,
};
use std::io;
use tokio::net::TcpListener;

/// A language and the greeting in it.
type Greeting = (LanguageTag<&'static str>, &'static str);

/// The greeting for a reader who understands none of the languages.
const ENGLISH: Greeting = (tag!("en"), "Hello");

/// The greetings that the service has. The tags are checked when it compiles.
static GREETINGS: [Greeting; 4] = [ENGLISH, (tag!("de"), "Guten Tag"), (tag!("de-CH"), "Grüezi"), (tag!("fr"), "Bonjour")];

/// Greets the reader. `Content-Language` names the language of the text. `Vary` tells a cache that another reader can get another one.
async fn greet(AcceptLanguage(ranges): AcceptLanguage) -> impl IntoResponse {
    let languages = GREETINGS.iter().map(|(language, _)| language);
    let found = lookup(&ranges, languages, LookupTrim::DropExtensionsAndPrivateUse);
    let (language, text) = GREETINGS.iter().find(|(language, _)| Some(language) == found).unwrap_or(&ENGLISH);
    ([(CONTENT_LANGUAGE, language.into_inner()), (VARY, "accept-language")], *text)
}

/// The routes of the service.
fn app() -> Router {
    Router::new().route("/", get(greet))
}

#[tokio::main]
async fn main() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:3000").await?;
    println!("listening on http://{}", listener.local_addr()?);
    axum::serve(listener, app()).await
}
