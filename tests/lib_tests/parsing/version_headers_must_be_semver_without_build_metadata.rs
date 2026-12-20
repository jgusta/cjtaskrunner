#[test]
fn version_headers_must_be_semver_without_build_metadata() {
    let leading_zero = parse_task_file("@version app 01.2.3\nrun:\n  true\n", Path::new("cjtasks"))
        .expect_err("leading zeros should fail");
    assert!(leading_zero
        .to_string()
        .contains("version '01.2.3' must be semantic version"));

    let build_metadata = parse_task_file(
        "@version app 1.2.3+build\nrun:\n  true\n",
        Path::new("cjtasks"),
    )
    .expect_err("build metadata should fail");
    assert!(build_metadata.to_string().contains("semantic"));
}
