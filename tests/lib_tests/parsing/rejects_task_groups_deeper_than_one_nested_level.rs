#[test]
fn rejects_task_groups_deeper_than_one_nested_level() {
    let err = parse_task_file(
        "build:\n  dev:\n    fast:\n      true\n",
        Path::new("cjtasks"),
    )
    .expect_err("deep task group should fail");

    assert!(err.to_string().contains("limited to one level"));
}
