#[test]
fn rejected_shapes() {
    trybuild::TestCases::new().compile_fail("tests/ui/*.rs");
}
