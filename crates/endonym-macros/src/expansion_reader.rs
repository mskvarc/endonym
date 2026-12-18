//! Reads an expansion back as the call it makes or the compile error it raises, so tests compare what a macro writes with what the grammar parses.

use anyhow::{anyhow, bail};
use proc_macro2::TokenStream;
use proptest::test_runner::TestCaseError;
use syn::{Expr, Lit, LitStr, Path};

/// The two shapes a macro expands to, the call of a hidden constructor that builds the value or a `compile_error!` that refuses the literal.
pub(crate) enum Expansion {
    /// A call of a function, with its arguments.
    Call {
        /// The function's path, as written, such as `::endonym::range::BasicRange::from_macro`.
        function: String,
        /// The arguments, in order.
        arguments: Vec<Expr>,
    },
    /// A compile error and its message.
    Refusal(String),
}

/// The expansion `tokens` reads as.
///
/// # Errors
///
/// When `tokens` are neither a call of a function named by a path nor a `compile_error!` with a string literal.
pub(crate) fn read(tokens: TokenStream) -> anyhow::Result<Expansion> {
    let expression: Expr = syn::parse2(tokens)?;
    if let Expr::Call(call) = expression {
        return Ok(Expansion::Call {
            function: path_of(&call.func)?,
            arguments: call.args.into_iter().collect(),
        });
    }
    if let Expr::Macro(invocation) = expression
        && path_text(&invocation.mac.path) == "::core::compile_error"
    {
        return Ok(Expansion::Refusal(invocation.mac.parse_body::<LitStr>()?.value()));
    }
    bail!("an expansion that is neither a call nor a compile error")
}

/// The path `expression` names, its segments joined by `::`, such as `::endonym::tag::TagKind::Normal`.
///
/// # Errors
///
/// When `expression` is not a path.
pub(crate) fn path_of(expression: &Expr) -> anyhow::Result<String> {
    if let Expr::Path(path) = expression {
        Ok(path_text(&path.path))
    } else {
        bail!("an expression that is not a path")
    }
}

/// The text the string literal `expression` spells, its escapes resolved.
///
/// # Errors
///
/// When `expression` is not a string literal.
pub(crate) fn string_of(expression: &Expr) -> anyhow::Result<String> {
    if let Expr::Lit(literal) = expression
        && let Lit::Str(text) = &literal.lit
    {
        Ok(text.value())
    } else {
        Err(anyhow!("an expression that is not a string literal"))
    }
}

/// `path` as written, its segments joined by `::`.
fn path_text(path: &Path) -> String {
    let segments: Vec<String> = path.segments.iter().map(|segment| segment.ident.to_string()).collect();
    let joined = segments.join("::");
    if path.leading_colon.is_some() { ["::", &joined].concat() } else { joined }
}

/// The tokens `source` spells.
///
/// # Errors
///
/// When `source` does not lex as Rust tokens.
pub(crate) fn tokens(source: &str) -> anyhow::Result<TokenStream> {
    source.parse().map_err(|error| anyhow!("{source:?} does not lex: {error}"))
}

/// The outcome of a property whose check returned `result`, a failure that carries the error and its causes when the check failed.
///
/// # Errors
///
/// A [`TestCaseError`] failing the property when `result` is an error.
pub(crate) fn property_outcome(result: anyhow::Result<()>) -> Result<(), TestCaseError> {
    result.map_err(|error| TestCaseError::fail(format!("{error:#}")))
}
