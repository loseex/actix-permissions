#[test]
fn invalid_permission_attributes_and_handlers_fail_to_compile() {
    let tests = trybuild::TestCases::new();
    tests.compile_fail("tests/ui/permissions_empty.rs");
    tests.compile_fail("tests/ui/permissions_empty_name.rs");
    tests.compile_fail("tests/ui/permissions_invalid_mode.rs");
    tests.compile_fail("tests/ui/permissions_duplicate_mode.rs");
    tests.compile_fail("tests/ui/permissions_sync_handler.rs");
}
