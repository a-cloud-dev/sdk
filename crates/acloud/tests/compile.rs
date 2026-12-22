#![cfg(not(feature = "drafts"))]
//! Mistakes an author can make, and what the compiler then says.

#[test]
fn mistakes_are_explained() {
    trybuild::TestCases::new().compile_fail("tests/ui/*.rs");
}
