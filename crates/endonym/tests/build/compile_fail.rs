//! Parts the builder refuses at compile time.

use trybuild::TestCases;

/// RFC 5646 section 2.2.2 rule 4 reserves the second and third extended language positions, so the builder takes one extended language.
#[test]
fn a_second_extended_language_does_not_compile() {
    TestCases::new().compile_fail("tests/build/compile_fail/second_extlang.rs");
}
