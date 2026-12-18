//! The macros as a crate depending on `endonym` uses them. Literals the grammar accepts build `const` and `static` items, and literals it refuses, or arguments that are not one string literal, fail to compile with the error spanned on them.

use trybuild::TestCases;

#[test]
fn literals_the_grammar_accepts_build_const_and_static_items() {
    TestCases::new().pass("tests/macros/pass/*.rs");
}

#[test]
fn literals_the_grammar_refuses_fail_to_compile_with_its_error() {
    TestCases::new().compile_fail("tests/macros/compile_fail/*.rs");
}
